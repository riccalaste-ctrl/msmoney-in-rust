import type { ScreenProps } from "../App";
import { PropertyAnalysisPanel } from "../components/PropertyAnalysisPanel";

export function Property({ bundle, privacy }: ScreenProps) {
  return (
    <div className="grid grid-cols-12 gap-4">
      <PropertyAnalysisPanel bundle={bundle} privacy={privacy} />
    </div>
  );
}
