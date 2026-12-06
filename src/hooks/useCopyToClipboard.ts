import { useState, useCallback, useRef, useEffect } from "react";
import { useToast } from "@/components/ui/Toast";

export function useCopyToClipboard(resetDelay = 1500) {
  const [copiedKey, setCopiedKey] = useState<string | null>(null);
  const { addToast } = useToast();
  const timerRef = useRef<ReturnType<typeof setTimeout>>();

  useEffect(() => {
    return () => {
      if (timerRef.current) clearTimeout(timerRef.current);
    };
  }, []);

  const copy = useCallback(
    async (value: string | null | undefined, label: string) => {
      if (value === null || value === undefined || value === "") {
        addToast("warning", `No hay valor de  registrado`);
        return;
      }
      try {
        await navigator.clipboard.writeText(value);
        addToast("success", `Hash ${label} copiado al portapapeles`);
        setCopiedKey(label);
        if (timerRef.current) clearTimeout(timerRef.current);
        timerRef.current = setTimeout(() => setCopiedKey(null), resetDelay);
      } catch {
        addToast("error", "Error al copiar el hash");
      }
    },
    [addToast, resetDelay]
  );

  return { copiedKey, copy };
}
