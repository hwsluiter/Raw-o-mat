import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { invoke } from '@tauri-apps/api/core';
import { toast } from 'react-toastify';
import { Eraser, Loader2 } from 'lucide-react';
import Slider, { SliderChangeEvent } from '../ui/Slider';
import { Adjustments, ColorAdjustment } from '../../utils/adjustments';
import { Invokes } from '../../types/invokes';
import { useEditorStore } from '../../store/useEditorStore';

interface FadeCorrectionControlProps {
  adjustments: Adjustments;
  setAdjustments(adjustments: Partial<Adjustments> | ((prev: Adjustments) => Adjustments)): void;
  onDragStateChange?: (isDragging: boolean) => void;
}

// Raw-o-mat: removes the red cast of faded prints and slides. The button measures the
// picture (adjustments/fade_correction.rs), the sliders only blend the measured result.
export default function FadeCorrectionControl({
  adjustments,
  setAdjustments,
  onDragStateChange,
}: FadeCorrectionControlProps) {
  const { t } = useTranslation();
  const [isMeasuring, setIsMeasuring] = useState(false);
  const amount = adjustments.fadeAmount ?? 0;

  const measure = async () => {
    if (!useEditorStore.getState().selectedImage?.isReady) return;
    setIsMeasuring(true);
    try {
      const measured: Partial<Adjustments> = await invoke(Invokes.CalculateFadeCorrection);
      setAdjustments((prev: Adjustments) => ({ ...prev, ...measured }));
    } catch (err) {
      toast.error(`${t('adjustments.color.fadeFailed')}: ${err}`);
    } finally {
      setIsMeasuring(false);
    }
  };

  const change = (key: ColorAdjustment, value: number) =>
    setAdjustments((prev: Adjustments) => ({ ...prev, [key]: value }));

  return (
    <div className="mt-3 space-y-2">
      <button
        type="button"
        onClick={measure}
        disabled={isMeasuring}
        data-tooltip={t('adjustments.color.fadeRemoveTooltip')}
        className="flex w-full items-center justify-center gap-2 rounded-md bg-surface px-3 py-2 text-sm text-text-primary hover:bg-card-active transition-colors"
      >
        {isMeasuring ? (
          <Loader2 size={14} className="animate-spin shrink-0" />
        ) : (
          <Eraser size={14} className="shrink-0" />
        )}
        {t('adjustments.color.fadeRemove')}
      </button>
      {amount > 0 && (
        <>
          <Slider
            resetKey="fadeAmount"
            label={t('adjustments.color.fadeAmount')}
            max={100}
            min={0}
            onChange={(e: SliderChangeEvent) => change(ColorAdjustment.FadeAmount, Number(e.target.value))}
            step={1}
            value={amount}
            onDragStateChange={onDragStateChange}
          />
          <Slider
            resetKey="fadeMidtones"
            defaultValue={100}
            label={t('adjustments.color.fadeMidtones')}
            max={100}
            min={0}
            onChange={(e: SliderChangeEvent) => change(ColorAdjustment.FadeMidtones, Number(e.target.value))}
            step={1}
            value={adjustments.fadeMidtones ?? 100}
            onDragStateChange={onDragStateChange}
          />
        </>
      )}
    </div>
  );
}
