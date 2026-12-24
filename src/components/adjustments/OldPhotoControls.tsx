import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { invoke } from '@tauri-apps/api/core';
import { toast } from 'react-toastify';
import { Contrast, Crop, Focus, Loader2, ScanFace, Sparkles } from 'lucide-react';
import clsx from 'clsx';
import Slider, { SliderChangeEvent } from '../ui/Slider';
import { Adjustments } from '../../utils/adjustments';
import { Invokes } from '../../types/invokes';
import { useEditorStore } from '../../store/useEditorStore';

interface OldPhotoControlProps {
  adjustments: Adjustments;
  setAdjustments(adjustments: Partial<Adjustments> | ((prev: Adjustments) => Adjustments)): void;
  onDragStateChange?: (isDragging: boolean) => void;
}

type OldPhotoKey =
  | 'oldPhotoTone'
  | 'oldPhotoSharpen'
  | 'oldPhotoToningAmount'
  | 'oldPhotoDust'
  | 'oldPhotoCracks'
  | 'oldPhotoSmooth'
  | 'oldPhotoEven'
  | 'oldPhotoFaces';

// What one click on "repair everything" switches on. Cracks stay moderate: the search
// also takes thin bright lines of the motif (a necklace, piping) for cracks.
const REPAIR_ALL: Partial<Adjustments> = {
  oldPhotoDust: 50,
  oldPhotoCracks: 50,
  oldPhotoSmooth: 30,
  oldPhotoEven: 50,
};

const BUTTON =
  'flex flex-1 items-center justify-center gap-2 whitespace-nowrap rounded-md bg-surface px-3 py-2 text-sm text-text-primary hover:bg-card-active transition-colors';

function useOldPhotoSlider({ adjustments, setAdjustments, onDragStateChange }: OldPhotoControlProps) {
  const { t } = useTranslation();
  return (key: OldPhotoKey, defaultValue = 0, label: OldPhotoKey | 'facesStrength' = key) => (
    <Slider
      resetKey={key}
      defaultValue={defaultValue}
      label={t(`adjustments.oldPhotos.${label}`)}
      max={100}
      min={0}
      onChange={(e: SliderChangeEvent) =>
        setAdjustments((prev: Adjustments) => ({ ...prev, [key]: Number(e.target.value) }))
      }
      step={1}
      value={adjustments[key] ?? defaultValue}
      onDragStateChange={onDragStateChange}
    />
  );
}

// Raw-o-mat: exposure and contrast, sharpness and toning for scans of old prints.
// The buttons only set the sliders to 100; the picture maths is adjustments/old_photo.
export function OldPhotoLookControl(props: OldPhotoControlProps) {
  const { adjustments, setAdjustments } = props;
  const { t } = useTranslation();
  const slider = useOldPhotoSlider(props);
  const toning = adjustments.oldPhotoToning ?? 0;
  const toggle = (key: 'oldPhotoTone' | 'oldPhotoSharpen') =>
    setAdjustments((prev: Adjustments) => ({ ...prev, [key]: (prev[key] ?? 0) > 0 ? 0 : 100 }));

  return (
    <div className="space-y-2">
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => toggle('oldPhotoTone')}
          data-tooltip={t('adjustments.oldPhotos.toneTooltip')}
          className={clsx(BUTTON, (adjustments.oldPhotoTone ?? 0) > 0 && 'bg-card-active')}
        >
          <Contrast size={14} className="shrink-0" />
          {t('adjustments.oldPhotos.toneButton')}
        </button>
        <button
          type="button"
          onClick={() => toggle('oldPhotoSharpen')}
          data-tooltip={t('adjustments.oldPhotos.sharpenTooltip')}
          className={clsx(BUTTON, (adjustments.oldPhotoSharpen ?? 0) > 0 && 'bg-card-active')}
        >
          <Focus size={14} className="shrink-0" />
          {t('adjustments.oldPhotos.sharpenButton')}
        </button>
      </div>
      {(adjustments.oldPhotoTone ?? 0) > 0 && slider('oldPhotoTone')}
      {(adjustments.oldPhotoSharpen ?? 0) > 0 && slider('oldPhotoSharpen')}
      <div className="flex flex-wrap gap-2 pt-1">
        {(['toningKeep', 'toningNeutral', 'toningSepia'] as const).map((label, kind) => (
          <button
            key={label}
            type="button"
            onClick={() => setAdjustments((prev: Adjustments) => ({ ...prev, oldPhotoToning: kind }))}
            data-tooltip={t(`adjustments.oldPhotos.${label}Tooltip`)}
            className={clsx(BUTTON, toning === kind && 'bg-card-active')}
          >
            {t(`adjustments.oldPhotos.${label}`)}
          </button>
        ))}
      </div>
      {toning > 0 && slider('oldPhotoToningAmount', 100)}
    </div>
  );
}

// Raw-o-mat: repairs for scans of old prints. Border and skew go to the normal crop
// and rotation, everything else is a strength slider for adjustments/old_photo.
export function OldPhotoRepairControl(props: OldPhotoControlProps) {
  const { setAdjustments } = props;
  const { t } = useTranslation();
  const slider = useOldPhotoSlider(props);
  const [isSearching, setIsSearching] = useState(false);

  const findFrame = async () => {
    const { selectedImage, adjustments } = useEditorStore.getState();
    if (!selectedImage?.isReady) return;
    setIsSearching(true);
    try {
      const frame: Partial<Adjustments> | null = await invoke(Invokes.CalculateOldPhotoFrame, {
        jsAdjustments: adjustments,
      });
      if (frame === null) {
        toast.info(t('adjustments.oldPhotos.frameNotFound'));
        return;
      }
      setAdjustments((prev: Adjustments) => ({ ...prev, ...frame }));
    } catch (err) {
      toast.error(`${t('adjustments.oldPhotos.frameFailed')}: ${err}`);
    } finally {
      setIsSearching(false);
    }
  };

  return (
    <div className="space-y-2">
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={findFrame}
          disabled={isSearching}
          data-tooltip={t('adjustments.oldPhotos.frameTooltip')}
          className={BUTTON}
        >
          {isSearching ? (
            <Loader2 size={14} className="animate-spin shrink-0" />
          ) : (
            <Crop size={14} className="shrink-0" />
          )}
          {t('adjustments.oldPhotos.frameButton')}
        </button>
        <button
          type="button"
          onClick={() => setAdjustments((prev: Adjustments) => ({ ...prev, ...REPAIR_ALL }))}
          data-tooltip={t('adjustments.oldPhotos.repairAllTooltip')}
          className={BUTTON}
        >
          <Sparkles size={14} className="shrink-0" />
          {t('adjustments.oldPhotos.repairAllButton')}
        </button>
      </div>
      {slider('oldPhotoDust')}
      {slider('oldPhotoCracks')}
      {slider('oldPhotoSmooth')}
      {slider('oldPhotoEven')}
    </div>
  );
}

// What one click on "improve faces" sets. Not the full strength: the network draws
// a modern, smooth face, and some of the print should stay.
const FACES_STRENGTH = 70;

// Raw-o-mat: AI face restoration (ai/face_restore.rs). Only large upright faces are
// redrawn. The models are not downloaded; without them the picture stays as it is.
export function OldPhotoFacesControl(props: OldPhotoControlProps) {
  const { adjustments, setAdjustments } = props;
  const { t } = useTranslation();
  const slider = useOldPhotoSlider(props);
  const [modelsReady, setModelsReady] = useState(true);
  const isOn = (adjustments.oldPhotoFaces ?? 0) > 0;
  const progress = useEditorStore((state) =>
    state.selectedImage ? state.faceRestoreProgress[state.selectedImage.path] : undefined,
  );

  useEffect(() => {
    invoke<boolean>(Invokes.FaceRestoreModelsReady)
      .then(setModelsReady)
      .catch(() => setModelsReady(false));
  }, [isOn]);

  return (
    <div className="space-y-2">
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() =>
            setAdjustments((prev: Adjustments) => ({
              ...prev,
              oldPhotoFaces: (prev.oldPhotoFaces ?? 0) > 0 ? 0 : FACES_STRENGTH,
            }))
          }
          data-tooltip={t('adjustments.oldPhotos.facesTooltip')}
          className={clsx(BUTTON, isOn && 'bg-card-active')}
        >
          <ScanFace size={14} className="shrink-0" />
          {t('adjustments.oldPhotos.facesButton')}
        </button>
      </div>
      {isOn && slider('oldPhotoFaces', 0, 'facesStrength')}
      {progress !== undefined && (
        <div className="flex items-center justify-center gap-2 text-xs text-text-secondary">
          <Loader2 size={14} className="animate-spin shrink-0" />
          {t('adjustments.oldPhotos.facesRunning')} {Math.round(progress * 100)} %
        </div>
      )}
      <p className="text-xs text-text-secondary">
        {t(modelsReady ? 'adjustments.oldPhotos.facesHint' : 'adjustments.oldPhotos.facesModelsMissing')}
      </p>
    </div>
  );
}
