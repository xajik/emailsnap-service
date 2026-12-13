import { describe, expect, it } from "vitest";
import { previewPattern, validatePattern } from "./pattern";

describe("pattern", () => {
  it("previews the user example", () => {
    expect(previewPattern("name_surname_medical_condition_dd-mm-yyyy", new Date(2025, 11, 31))).toBe("john_smith_diabetes_type2_31-12-2025");
  });
  it("validates", () => {
    expect(validatePattern("")).toBeTruthy();
    expect(validatePattern("a/b")).toBeTruthy();
    expect(validatePattern("name_dd-mm-yyyy")).toBeNull();
  });
});
