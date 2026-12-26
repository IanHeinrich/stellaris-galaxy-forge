//! The portrait each species of an empire is listed with.

use sgf_core::document::Document;
use sgf_core::entity;

use crate::common;

#[test]
fn an_empires_species_each_have_the_face_of_their_own_page() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let doc = Document::load(common::SAMPLE).expect("the sample opens");
    let mut list = entity::get_empire_species(&doc, 0).expect("an empire");
    gd.resolve_species_faces(&mut list);
    assert!(!list.is_empty());
    for species in &list {
        let page = entity::get_species(&doc, species.id).expect("a page");
        let face = gd.species_face(page.id, page.portrait, page.class, page.gender);
        assert!(face.is_some(), "species {}", species.id);
        assert_eq!(species.face, face, "species {}", species.id);
    }
}
