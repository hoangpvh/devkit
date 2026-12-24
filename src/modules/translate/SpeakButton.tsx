import { Square, Volume2 } from "lucide-react";

interface SpeakButtonProps {
  speaking: boolean;
  onClick: () => void;
  label: string;
}

export function SpeakButton({ speaking, onClick, label }: SpeakButtonProps) {
  return (
    <button className={`speak-button ${speaking ? "speaking" : ""}`} title={speaking ? "Dừng đọc" : `Đọc ${label.toLowerCase()}`} onClick={onClick}>
      {speaking ? <Square size={10} fill="currentColor" /> : <Volume2 size={13} />}
      {speaking ? "Dừng" : label}
    </button>
  );
}
