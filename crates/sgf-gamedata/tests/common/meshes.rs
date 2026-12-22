//! `.mesh` files and flat textures, for tests that bake models they write themselves.

/// One mesh of a shape the test writes: its vertices, triangles, shader and diffuse map.
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub triangles: Vec<[i32; 3]>,
    pub shader: &'static str,
    pub diffuse: Option<&'static str>,
    /// Where the joint `spine` stands when the mesh is made, which every vertex is bound to.
    pub spine: Option<[f32; 3]>,
}

/// A box `2x` world units along model X, `2y` along Y and `2z` along Z, centred on the origin,
/// its faces wound counter-clockwise seen from outside, as the game's meshes are.
pub fn cuboid(x: f32, y: f32, z: f32) -> MeshData {
    let positions = (0..8)
        .map(|i| {
            let pick = |bit: u32, v: f32| if i & bit == 0 { -v } else { v };
            [pick(1, x), pick(2, y), pick(4, z)]
        })
        .collect();
    let faces: [[i32; 4]; 6] = [
        [0, 1, 3, 2],
        [4, 6, 7, 5],
        [0, 4, 5, 1],
        [2, 3, 7, 6],
        [0, 2, 6, 4],
        [1, 5, 7, 3],
    ];
    MeshData {
        positions,
        triangles: faces
            .iter()
            .flat_map(|[a, b, c, d]| [[*a, *c, *b], [*a, *d, *c]])
            .collect(),
        shader: "PdxMeshStandard",
        diffuse: None,
        spine: None,
    }
}

/// The game's binary format of objects and their properties.
struct Pdx(Vec<u8>);

impl Pdx {
    fn new() -> Self {
        Self(b"@@b@".to_vec())
    }

    fn object(&mut self, depth: usize, name: &str) {
        self.0.extend(std::iter::repeat_n(b'[', depth));
        self.0.extend(name.as_bytes());
        self.0.push(0);
    }

    fn header(&mut self, name: &str, kind: u8, count: usize) {
        self.0.push(b'!');
        self.0.push(name.len() as u8);
        self.0.extend(name.as_bytes());
        self.0.push(kind);
        self.0.extend((count as u32).to_le_bytes());
    }

    fn floats(&mut self, name: &str, values: &[f32]) {
        self.header(name, b'f', values.len());
        self.0.extend(values.iter().flat_map(|v| v.to_le_bytes()));
    }

    fn ints(&mut self, name: &str, values: &[i32]) {
        self.header(name, b'i', values.len());
        self.0.extend(values.iter().flat_map(|v| v.to_le_bytes()));
    }

    fn text(&mut self, name: &str, value: &str) {
        self.header(name, b's', 1);
        self.0.extend((value.len() as u32 + 1).to_le_bytes());
        self.0.extend(value.as_bytes());
        self.0.push(0);
    }
}

/// A binary `.mesh` file of `shapes`, each a name and its meshes.
pub fn mesh_file(shapes: &[(&str, Vec<MeshData>)]) -> Vec<u8> {
    let mut mesh = Pdx::new();
    mesh.object(1, "object");
    for (name, meshes) in shapes {
        mesh.object(2, name);
        for data in meshes {
            let count = data.positions.len();
            mesh.object(3, "mesh");
            mesh.floats("p", data.positions.as_flattened());
            mesh.floats("n", &[0.0, 1.0, 0.0].repeat(count));
            mesh.floats("u0", &[0.5, 0.5].repeat(count));
            mesh.ints("tri", data.triangles.as_flattened());
            mesh.object(4, "material");
            mesh.text("shader", data.shader);
            if let Some(diffuse) = data.diffuse {
                mesh.text("diff", diffuse);
            }
            if data.spine.is_some() {
                mesh.object(4, "skin");
                mesh.ints("bones", &[1]);
                mesh.ints("ix", &[1, -1, -1, -1].repeat(count));
                mesh.floats("w", &[1.0, 0.0, 0.0, 0.0].repeat(count));
            }
        }
        if let Some([x, y, z]) = meshes.iter().find_map(|data| data.spine) {
            mesh.object(3, "skeleton");
            let turn = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
            mesh.object(4, "root");
            mesh.ints("ix", &[0]);
            mesh.floats("tx", &[&turn[..], &[0.0; 3]].concat());
            mesh.object(4, "spine");
            mesh.ints("ix", &[1]);
            mesh.ints("pa", &[0]);
            mesh.floats("tx", &[&turn[..], &[-x, -y, -z]].concat());
        }
    }
    mesh.0
}

/// A binary `.anim` file that starts with each of `joints` at a place against its parent.
pub fn anim_file(joints: &[(&str, [f32; 3])]) -> Vec<u8> {
    let mut anim = Pdx::new();
    anim.object(1, "info");
    for (name, at) in joints {
        anim.object(2, name);
        anim.floats("t", at);
        anim.floats("q", &[0.0, 0.0, 0.0, -1.0]);
        anim.floats("s", &[1.0]);
    }
    anim.0
}

/// A 4×4 texture of one colour.
pub fn solid(texel: [u8; 4]) -> Vec<u8> {
    super::dds(4, &[vec![texel; 16]])
}
