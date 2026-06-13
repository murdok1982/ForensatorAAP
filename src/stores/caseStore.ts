import { create } from "zustand";
import type { Case } from "@/lib/types";

interface CaseState {
  activeCase: Case | null;
  setActiveCase: (c: Case | null) => void;
}

export const useCaseStore = create<CaseState>((set) => ({
  activeCase: null,
  setActiveCase: (c) => set({ activeCase: c }),
}));
