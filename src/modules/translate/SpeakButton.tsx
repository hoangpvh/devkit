import { Square, Volume2 } from "lucide-react";
import { useTranslator } from "../../lib/preferences";

interface SpeakButtonProps {
  speaking: boolean;
  onClick: () => void;
  label: string;
}

export function SpeakButton({ speaking, onClick, label }: SpeakButtonProps) {
  const t = useTranslator();
  return (
    <button
      className={`speak-button ${speaking ? "speaking" : ""}`}
      title={speaking ? t("translate.stopListening") : t("translate.listen")}
      onClick={onClick}
    >
      {speaking ? <Square size={10} fill="currentColor" /> : <Volume2 size={13} />}
      {speaking ? t("common.stop") : label}
    </button>
  );
}
