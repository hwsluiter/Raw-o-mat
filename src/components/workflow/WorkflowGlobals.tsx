import { useEffect } from 'react';
import FilingMenuOverlay, { useWorkflowKeys } from './FilingMenu';
import ManualModal from './ManualModal';
import WorkflowToast from './WorkflowToast';
import { useUsageTracking } from './usage';
import { useWorkflowStore } from './workflowStore';
import { useSettingsStore } from '../../store/useSettingsStore';
import { useUIStore } from '../../store/useUIStore';
import { LibraryDisplayMode } from '../../types/settings';

/** Culling view gets the most room: hide "Sources" (left panel) while it is open. */
function useCullingSpace() {
  useEffect(() => {
    // start from "unknown" so a culling view that is already on at start also hides Sources
    let previous: LibraryDisplayMode | undefined = undefined;
    let leftWasVisible: boolean | null = null;
    const apply = (mode: LibraryDisplayMode | undefined) => {
      if (mode === previous) return;
      const ui = useUIStore.getState();
      if (mode === LibraryDisplayMode.Cull) {
        leftWasVisible = ui.uiVisibility.leftPanel;
        if (leftWasVisible) ui.setUI({ uiVisibility: { ...ui.uiVisibility, leftPanel: false } });
      } else if (previous === LibraryDisplayMode.Cull && leftWasVisible) {
        ui.setUI({ uiVisibility: { ...ui.uiVisibility, leftPanel: true } });
        leftWasVisible = null;
      }
      previous = mode;
    };
    apply(useSettingsStore.getState().appSettings?.libraryDisplayMode);
    return useSettingsStore.subscribe((state) => apply(state.appSettings?.libraryDisplayMode));
  }, []);
}

/** Raw-o-mat workflow pieces that live once per window. */
export default function WorkflowGlobals() {
  useWorkflowKeys();
  useCullingSpace();
  useUsageTracking();
  useEffect(() => {
    useWorkflowStore
      .getState()
      .load()
      .catch(() => {});
  }, []);
  return (
    <>
      <FilingMenuOverlay />
      <ManualModal />
      <WorkflowToast />
    </>
  );
}
