import { KeepAwakeCard } from "./KeepAwakeCard";
import { KeyboardLockCard } from "./KeyboardLockCard";

export function UtilitiesView() {
  return (
    <div className="module utilities">
      <KeyboardLockCard />
      <KeepAwakeCard />
    </div>
  );
}
