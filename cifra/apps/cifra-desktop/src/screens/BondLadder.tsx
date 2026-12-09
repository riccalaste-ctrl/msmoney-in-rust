import type { ScreenProps } from "../App";
import { BondLadderPlanner } from "../components/BondLadderPlanner";

export function BondLadder({ bundle, privacy }: ScreenProps) {
  return (
    <div className="grid grid-cols-12 gap-4">
      <BondLadderPlanner bundle={bundle} privacy={privacy} />
    </div>
  );
}
