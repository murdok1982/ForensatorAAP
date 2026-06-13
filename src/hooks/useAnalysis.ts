import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { useAuthStore } from "@/stores/authStore";
import { useToast } from "@/components/ui/Toast";
import type { AnalysisResult } from "@/lib/types";

export type AnalysisState = "idle" | "running" | "done" | "failed";

export function getAnalysisState(mutation: {
  isPending: boolean;
  isError: boolean;
  isSuccess: boolean;
}): AnalysisState {
  if (mutation.isPending) return "running";
  if (mutation.isError) return "failed";
  if (mutation.isSuccess) return "done";
  return "idle";
}

export function useForensicAnalysis(mutationFn: () => Promise<AnalysisResult>) {
  const user = useAuthStore((s) => s.user);
  const { addToast } = useToast();
  const [evidenceId, setEvidenceId] = useState("");

  const mutation = useMutation<AnalysisResult, Error>({
    mutationFn,
    onSuccess: (data: AnalysisResult) => {
      addToast("success", data.message);
    },
    onError: (err: Error) => {
      addToast("error", err.message);
    },
  });

  const estado = getAnalysisState(mutation);

  return { user, evidenceId, setEvidenceId, mutation, estado, addToast };
}
