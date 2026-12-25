import { BatteryFull, ChevronUp, Volume2, Wifi } from "lucide-react";
import { useTranslator } from "../lib/preferences";

export function TaskbarPicture() {
  const { language } = useTranslator();
  const now = new Date();
  const day = new Intl.DateTimeFormat(language, { dateStyle: "short" }).format(now);
  const time = new Intl.DateTimeFormat(language, { timeStyle: "short" }).format(now);

  return (
    <div className="menu-bar-picture taskbar-picture" aria-hidden>
      <ChevronUp size={14} />
      <span className="menu-bar-devkit">
        <img src="/devkit-icon.png" alt="" width={18} height={18} />
      </span>
      <Wifi size={14} />
      <Volume2 size={14} />
      <BatteryFull size={16} />
      <span className="taskbar-clock">
        <span>{time}</span>
        <span>{day}</span>
      </span>
    </div>
  );
}
