import { useDocs } from "./docs-provider.js";
import { FidelityPill } from "./fidelity-pill.js";

export { FidelityPill, type FidelityPillProps } from "./fidelity-pill.js";

/**
 * Quiet Document Fidelity indicator beside the document title:
 * a subtle green checkmark when everything matches cleanly, or a neutral question mark
 * when fonts or styles were approximated. Never alarms the user; clicking opens the
 * Document Fidelity popover with full details.
 */
export function DocsFidelityPill({ className }: { className?: string }) {
  const {
    state,
    fidelityOpen,
    setFidelityOpen,
    reportFidelityEnabled,
    openReportDialog,
  } = useDocs();
  const report = state.fidelity;
  if (state.name === null || report === null) {
    return null;
  }

  return (
    <FidelityPill
      report={report}
      open={fidelityOpen}
      onOpenChange={setFidelityOpen}
      {...(reportFidelityEnabled ? { onReportFidelity: openReportDialog } : {})}
      {...(className ? { className } : {})}
    />
  );
}
