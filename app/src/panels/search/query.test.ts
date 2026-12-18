import { describe, expect, it } from "vitest";
import { t } from "../../lib/i18n";
import {
  GROUP_LABELS,
  KIND_ORDER,
  nextPrefix,
  parseQuery,
  prefixLabel,
  sublineKeys,
} from "./query";

describe("sublineKeys", () => {
  it("asks for the planet class and what a system matched on", () => {
    expect(
      sublineKeys([
        { planet_class: "pc_arid", matched_on: null },
        { planet_class: null, matched_on: "pc_gaia" },
        { planet_class: null, matched_on: null },
      ]),
    ).toEqual(["pc_arid", "pc_gaia"]);
  });
});

describe("palette query", () => {
  it("reads a kind prefix or none", () => {
    expect(parseQuery("ether")).toEqual({ kind: null, text: "ether" });
    expect(parseQuery("e:vex")).toEqual({ kind: "country", text: "vex" });
    expect(parseQuery("P: earth")).toEqual({ kind: "planet", text: "earth" });
    expect(parseQuery("f:")).toEqual({ kind: "fleet", text: "" });
    expect(parseQuery("n:mia")).toEqual({ kind: "nebula", text: "mia" });
    expect(parseQuery("s:sol")).toEqual({ kind: "system", text: "sol" });
    expect(parseQuery("t:pulsar")).toEqual({ kind: "star_type", text: "pulsar" });
    expect(parseQuery("T: g")).toEqual({ kind: "star_type", text: "g" });
    expect(parseQuery("  sol ")).toEqual({ kind: null, text: "sol" });
  });

  it("a colon that is not a prefix stays part of the query", () => {
    expect(parseQuery("x:thing")).toEqual({ kind: null, text: "x:thing" });
  });

  it("Tab keeps the words and cycles the prefix back to everything", () => {
    expect(nextPrefix("sol")).toBe("s:sol");
    expect(nextPrefix("s:sol")).toBe("e:sol");
    expect(nextPrefix("e:sol")).toBe("p:sol");
    expect(nextPrefix("p:sol")).toBe("f:sol");
    expect(nextPrefix("f:sol")).toBe("n:sol");
    expect(nextPrefix("n:sol")).toBe("t:sol");
    expect(nextPrefix("t:sol")).toBe("sol");
  });

  it("lists star types above systems, under their own heading", () => {
    expect(KIND_ORDER[0]).toBe("star_type");
    expect(KIND_ORDER[1]).toBe("system");
    expect(t(GROUP_LABELS.star_type)).toBe("Star types");
    expect(prefixLabel(parseQuery("t:red"))).toBe("Star types");
  });
});
