import { memo } from 'react';
import { useTranslation } from 'react-i18next';
import AdjustmentSubSection from './AdjustmentSubSection';
import FadeCorrectionControl from './FadeCorrectionControl';
import {
  Adjustments,
  areSectionPropsEqual,
  getAdjustmentToolOrder,
  getHiddenAdjustmentTools,
} from '../../utils/adjustments';
import { AppSettings } from '../../types/settings';

interface OldPhotosPanelProps {
  adjustments: Adjustments;
  setAdjustments(adjustments: Partial<Adjustments> | ((prev: Adjustments) => Adjustments)): void;
  appSettings: AppSettings | null;
  onDragStateChange?: (isDragging: boolean) => void;
}

// Raw-o-mat: the section "Alte Fotos" for scans of old prints and slides. Every tool
// is a sub-section of its own: add its id to ADJUSTMENT_SECTION_TOOLS.oldPhotos and
// its adjustment keys to ADJUSTMENT_SECTIONS.oldPhotos (utils/adjustments.ts).
function OldPhotosPanel({ adjustments, setAdjustments, appSettings, onDragStateChange }: OldPhotosPanelProps) {
  const { t } = useTranslation();
  const hiddenTools = getHiddenAdjustmentTools(appSettings?.adjustmentLayout);
  const toolOrder = getAdjustmentToolOrder('oldPhotos', appSettings?.adjustmentLayout?.toolOrder);

  return (
    <div className="flex flex-col gap-4">
      {!hiddenTools.includes('fadeCorrection') && (
        <AdjustmentSubSection
          id="fadeCorrection"
          order={toolOrder.indexOf('fadeCorrection')}
          title={t('adjustments.oldPhotos.fadeCorrection')}
        >
          <FadeCorrectionControl
            adjustments={adjustments}
            setAdjustments={setAdjustments}
            onDragStateChange={onDragStateChange}
          />
        </AdjustmentSubSection>
      )}
    </div>
  );
}

export default memo(OldPhotosPanel, areSectionPropsEqual('oldPhotos'));
