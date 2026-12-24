import { BatteryFull, Search, Wifi } from "lucide-react";
import { useTranslator } from "../lib/preferences";

export function MenuBarPicture() {
  const { language } = useTranslator();
  const now = new Date();
  const day = new Intl.DateTimeFormat(language, { weekday: "short", day: "numeric", month: "short" }).format(now);
  const time = new Intl.DateTimeFormat(language, { hour: "2-digit", minute: "2-digit" }).format(now);

  return (
    <div className="menu-bar-picture" aria-hidden>
      <span className="menu-bar-devkit">
        <img src="/menu-bar-icon.png" alt="" width={16} height={16} />
      </span>
      <Wifi size={14} />
      <BatteryFull size={16} />
      <Search size={13} />
      <span>{`${day}  ${time}`}</span>
    </div>
  );
}
