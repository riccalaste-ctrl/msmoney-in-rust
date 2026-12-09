import type { ScreenProps } from "../App";
import { FireMonteCarloPanel } from "../components/FireMonteCarloPanel";

export function Fire({ bundle, privacy }: ScreenProps) {
  return (
    <div className="grid grid-cols-12 gap-4">
      <FireMonteCarloPanel bundle={bundle} privacy={privacy} />
    </div>
  );
}
