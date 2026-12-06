import { describe, expect, it } from "vitest";
import { cn, formatBytes, getPriorityColor, getStatusColor } from "./utils";

describe("formatBytes", () => {
  it("returns an explicit dash for unknown sizes", () => {
    expect(formatBytes(null)).toBe("—");
    expect(formatBytes(undefined)).toBe("—");
  });

  it("formats known sizes", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1024)).toBe("1 KB");
    expect(formatBytes(1536)).toBe("1.5 KB");
  });
});

describe("status and priority colors", () => {
  it("does not throw for a null priority", () => {
    expect(getPriorityColor(null)).toBeTypeOf("string");
    expect(getPriorityColor(undefined)).toBeTypeOf("string");
  });

  it("maps known statuses", () => {
    expect(getStatusColor("open")).toBe("badge-info");
    expect(getStatusColor("closed")).toBe("badge-primary");
  });
});

describe("cn", () => {
  it("merges conditional classes", () => {
    expect(cn("a", false, "b")).toContain("a");
    expect(cn("a", false, "b")).toContain("b");
  });
});
