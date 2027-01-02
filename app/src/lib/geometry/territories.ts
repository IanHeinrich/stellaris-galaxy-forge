import { scanPiece, type PieceScan } from "./labelFit";
import { seatOf, type Seat } from "./seat";
import { bandOf, trimmedInner, type Region } from "./polygon";
import { InfluenceField, type TerritoryParams, type TerritorySystem } from "./territory";

/** A country's band and seam, each the territory less its inner part, and the band's inner part. */
export interface Banding {
  band: Region;
  seam: Region;
  inner: Region;
}

/** The band's and the seam's widths in world units where the field is as steep as round a lone system. */
export interface BandWidths {
  band: number;
  seam: number;
}

const NO_BAND: BandWidths = { band: 0, seam: 0 };

/** A region's outline, and each of its pieces scanned for its label. */
export interface Outline {
  /** The outline, traced from a field smooth enough to need no rounding. */
  outline: Region;
  scans: PieceScan[];
}

/** What the map draws of one country: its outline and band, and where each piece seats its label. */
export interface Shape extends Banding {
  /** Traced as an `Outline`'s is. */
  outline: Region;
  seats: Seat[];
}

export type Request =
  | {
      kind: "reset";
      epoch: number;
      systems: TerritorySystem[];
      params: TerritoryParams;
      bordered: number[];
      widths: BandWidths;
    }
  | { kind: "apply"; epoch: number; changed: TerritorySystem[]; removed: number[] }
  | { kind: "band"; epoch: number; widths: BandWidths }
  | {
      kind: "regions";
      epoch: number;
      systems: TerritorySystem[];
      params: TerritoryParams;
      /** Each group's key and the systems in it. */
      groups: [number, number[]][];
    };

export type Reply =
  | { kind: "reset"; epoch: number; shapes: [number, Shape][] }
  | { kind: "apply"; epoch: number; shapes: [number, Shape][]; removed: number[] }
  | { kind: "band"; epoch: number; bands: [number, Banding][] }
  | { kind: "regions"; epoch: number; outlines: [number, Outline][] };

/**
 * The territories of one galaxy, kept between edits as an influence field so a delta
 * recomputes only the tiles its systems reach. `reset` takes a whole galaxy and answers with
 * every bordered country's shape; `apply` takes the systems an op changed or removed and
 * answers with the countries whose outline changed and the ones left with none; `band`
 * re-traces only the bands, for new widths, and answers with the countries whose band changed.
 * `regions` stands apart from the field the others keep: see its own doc.
 */
export class Territories {
  private field: InfluenceField | null = null;
  private widths: BandWidths = NO_BAND;
  /** Each country's outline as last answered, which a band request leaves as it is. */
  private answered = new Map<number, Region>();

  reset(
    systems: Iterable<TerritorySystem>,
    params: TerritoryParams,
    bordered: Iterable<number>,
    widths: BandWidths = NO_BAND,
  ): Map<number, Shape> {
    this.widths = widths;
    this.answered = new Map();
    this.field = new InfluenceField(params, new Set(bordered), widths.band, widths.seam);
    this.field.reset(systems);
    return this.shapesOf(this.field.drawnOwners()).shapes;
  }

  apply(
    changed: TerritorySystem[],
    removed: number[],
  ): { shapes: Map<number, Shape>; removed: number[] } {
    if (!this.field) return { shapes: new Map(), removed: [] };
    return this.shapesOf(this.field.update(changed, removed));
  }

  band(widths: BandWidths): Map<number, Banding> {
    const out = new Map<number, Banding>();
    const field = this.field;
    if (!field) return out;
    this.widths = widths;
    for (const owner of field.setBand(widths.band, widths.seam)) {
      const region = this.answered.get(owner) ?? field.region(owner);
      out.set(owner, this.bandingOf(owner, region));
    }
    return out;
  }

  /**
   * Each group's outline, as if its systems were one country's and every other system were
   * unowned, so groups that share systems overlap. Each group gets a field of its own, traced and
   * dropped before the next: a held field for the bench galaxy is about 90 MB.
   */
  regions(
    systems: Iterable<TerritorySystem>,
    params: TerritoryParams,
    groups: Iterable<[number, Iterable<number>]>,
  ): Map<number, Outline> {
    const all = [...systems];
    const out = new Map<number, Outline>();
    for (const [key, ids] of groups) {
      const members = new Set(ids);
      const field = new InfluenceField(params, new Set([key]));
      field.reset(all.map((s) => ({ ...s, owner: members.has(s.id) ? key : null })));
      const region = field.region(key);
      if (region.length > 0)
        out.set(key, { outline: region, scans: region.map((piece) => scanPiece(piece)) });
    }
    return out;
  }

  /** One request answered, as the worker and the inline client both do it. */
  handle(request: Request): Reply {
    switch (request.kind) {
      case "reset": {
        const { systems, params, bordered, widths } = request;
        const shapes = this.reset(systems, params, bordered, widths);
        return { kind: "reset", epoch: request.epoch, shapes: [...shapes] };
      }
      case "apply": {
        const { shapes, removed } = this.apply(request.changed, request.removed);
        return { kind: "apply", epoch: request.epoch, shapes: [...shapes], removed };
      }
      case "band":
        return { kind: "band", epoch: request.epoch, bands: [...this.band(request.widths)] };
      case "regions": {
        const outlines = this.regions(request.systems, request.params, request.groups);
        return { kind: "regions", epoch: request.epoch, outlines: [...outlines] };
      }
      default:
        return request satisfies never;
    }
  }

  private shapesOf(owners: Iterable<number>): { shapes: Map<number, Shape>; removed: number[] } {
    const field = this.loaded();
    const shapes = new Map<number, Shape>();
    const removed: number[] = [];
    for (const owner of owners) {
      const region = field.region(owner);
      if (region.length === 0) {
        removed.push(owner);
        this.answered.delete(owner);
      } else {
        this.answered.set(owner, region);
        shapes.set(owner, {
          outline: region,
          seats: region.flatMap((piece) => seatOf(piece) ?? []),
          ...this.bandingOf(owner, region),
        });
      }
    }
    return { shapes, removed };
  }

  /** None while the field traces no band. */
  private bandingOf(owner: number, region: Region): Banding {
    const field = this.loaded();
    const inner = trimmedInner(region, field.inner(owner));
    const seamInner = trimmedInner(region, field.seamInner(owner));
    return {
      band: this.widths.band > 0 ? bandOf(region, inner) : [],
      seam: this.widths.seam > 0 ? bandOf(region, seamInner) : [],
      inner,
    };
  }

  private loaded(): InfluenceField {
    if (!this.field) throw new Error("territories asked for a shape before any reset");
    return this.field;
  }
}
