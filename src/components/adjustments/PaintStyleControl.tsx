import { useEffect, useState, MouseEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { ImageOff, Loader2, Upload } from 'lucide-react';
import Slider, { SliderChangeEvent } from '../ui/Slider';
import Text from '../ui/Text';
import { TextVariants } from '../../types/typography';
import { Adjustments, Effect } from '../../utils/adjustments';
import { Invokes } from '../../types/invokes';
import { useEditorStore } from '../../store/useEditorStore';
import { selectAiModelDownloadStatus, useProcessStore } from '../../store/useProcessStore';

const TEMPLATE_EXTENSIONS = ['jpg', 'jpeg', 'png', 'tif', 'tiff', 'webp', 'bmp'];

interface TemplatePreview {
  dataUrl: string;
  width: number;
  height: number;
}

interface PaintStyleControlProps {
  adjustments: Adjustments;
  setAdjustments(adjustments: Partial<Adjustments> | ((prev: Adjustments) => Adjustments)): void;
  onDragStateChange?: (isDragging: boolean) => void;
}

/** The square the backend cuts out of the template, in percent of its width and height. */
export const paintStyleCrop = (width: number, height: number, size: number, x: number, y: number) => {
  const short = Math.min(width, height);
  const side = Math.min(Math.max(Math.round((short * size) / 100), 1), short);
  const origin = (full: number, centre: number) =>
    Math.min(Math.max(Math.round((centre / 100) * full - side / 2), 0), full - side);
  return {
    left: (origin(width, x) / width) * 100,
    top: (origin(height, y) / height) * 100,
    width: (side / width) * 100,
    height: (side / height) * 100,
  };
};

export default function PaintStyleControl({ adjustments, setAdjustments, onDragStateChange }: PaintStyleControlProps) {
  const { t } = useTranslation();
  const progress = useEditorStore((state) =>
    state.selectedImage ? state.paintStyleProgress[state.selectedImage.path] : undefined,
  );
  const modelDownload = useProcessStore(selectAiModelDownloadStatus);
  const [preview, setPreview] = useState<TemplatePreview | null>(null);
  const [isMissing, setIsMissing] = useState(false);

  const path = adjustments.paintStylePath || null;
  const cropSize = adjustments.paintStyleCropSize ?? 40;
  const cropX = adjustments.paintStyleCropX ?? 50;
  const cropY = adjustments.paintStyleCropY ?? 50;

  useEffect(() => {
    let cancelled = false;
    setPreview(null);
    setIsMissing(false);
    if (!path) return;
    invoke<TemplatePreview>(Invokes.PaintStyleTemplatePreview, { path })
      .then((result) => !cancelled && setPreview(result))
      .catch(() => !cancelled && setIsMissing(true));
    return () => {
      cancelled = true;
    };
  }, [path]);

  const set = (key: Effect, value: number) =>
    setAdjustments((prev: Partial<Adjustments>) => ({ ...prev, [key]: value }) as Adjustments);

  const chooseTemplate = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: t('adjustments.effects.paintStyle'), extensions: TEMPLATE_EXTENSIONS }],
    });
    if (typeof selected !== 'string') return;
    const name = selected.split(/[\\/]/).pop() ?? selected;
    setAdjustments(
      (prev: Partial<Adjustments>) =>
        ({
          ...prev,
          paintStylePath: selected,
          paintStyleName: name,
          paintStyleEnabled: true,
          paintStyleCropX: 50,
          paintStyleCropY: 50,
        }) as Adjustments,
    );
  };

  const moveCrop = (event: MouseEvent<HTMLDivElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) return;
    const x = Math.round(((event.clientX - rect.left) / rect.width) * 100);
    const y = Math.round(((event.clientY - rect.top) / rect.height) * 100);
    setAdjustments(
      (prev: Partial<Adjustments>) =>
        ({
          ...prev,
          paintStyleCropX: Math.min(Math.max(x, 0), 100),
          paintStyleCropY: Math.min(Math.max(y, 0), 100),
        }) as Adjustments,
    );
  };

  const crop = preview ? paintStyleCrop(preview.width, preview.height, cropSize, cropX, cropY) : null;
  const slider = (key: Effect, label: string, value: number, defaultValue: number, min = 0) => (
    <Slider
      resetKey={key}
      label={label}
      max={100}
      min={min}
      step={1}
      value={value}
      defaultValue={defaultValue}
      onChange={(e: SliderChangeEvent) => set(key, parseInt(String(e.target.value), 10))}
      onDragStateChange={onDragStateChange}
      fillOrigin="min"
    />
  );

  return (
    <div className="space-y-3">
      <button
        type="button"
        onClick={chooseTemplate}
        className="flex w-full items-center justify-center gap-2 rounded-md bg-surface px-3 py-2 text-sm text-text-primary hover:bg-card-active transition-colors"
      >
        <Upload size={14} />
        {path ? t('adjustments.effects.paintStyleChange') : t('adjustments.effects.paintStyleChoose')}
      </button>

      {!path && (
        <Text variant={TextVariants.small} className="block text-text-secondary">
          {t('adjustments.effects.paintStyleNoTemplate')}
        </Text>
      )}

      {path && isMissing && (
        <div className="flex items-center gap-2 text-text-secondary">
          <ImageOff size={14} className="shrink-0" />
          <Text variant={TextVariants.small}>
            {t('adjustments.effects.paintStyleMissing', { name: adjustments.paintStyleName ?? path })}
          </Text>
        </div>
      )}

      {preview && crop && (
        <div>
          <div className="flex justify-center">
            <div
              className="relative inline-block cursor-crosshair select-none overflow-hidden rounded-sm"
              onClick={moveCrop}
            >
              <img
                src={preview.dataUrl}
                alt={adjustments.paintStyleName ?? ''}
                draggable={false}
                className="block max-h-56 max-w-full rounded-sm"
              />
              <div
                className="pointer-events-none absolute border-2 border-white"
                style={{
                  left: `${crop.left}%`,
                  top: `${crop.top}%`,
                  width: `${crop.width}%`,
                  height: `${crop.height}%`,
                  boxShadow: '0 0 0 1px rgba(0,0,0,0.7), 0 0 0 9999px rgba(0,0,0,0.35)',
                }}
              />
            </div>
          </div>
          <Text variant={TextVariants.small} className="mt-1 block text-text-secondary">
            {t('adjustments.effects.paintStyleCropHint')}
          </Text>
        </div>
      )}

      {progress !== undefined && (
        <div className="flex items-center justify-center gap-2 text-text-secondary">
          <Loader2 size={14} className="animate-spin shrink-0" />
          <Text variant={TextVariants.small}>
            {modelDownload
              ? `${t('editor.masks.settings.aiModelDownloading')} ${modelDownload}`
              : t('adjustments.effects.paintStyleRunning')}
          </Text>
        </div>
      )}

      {path && !isMissing && (
        <>
          {slider(
            Effect.PaintStyleStrength,
            t('adjustments.effects.paintStyleStrength'),
            adjustments.paintStyleStrength ?? 100,
            100,
          )}
          {slider(
            Effect.PaintStyleColor,
            t('adjustments.effects.paintStyleColor'),
            adjustments.paintStyleColor ?? 50,
            50,
          )}
          {slider(
            Effect.PaintStyleStroke,
            t('adjustments.effects.paintStyleStroke'),
            adjustments.paintStyleStroke ?? 50,
            50,
          )}
          {slider(Effect.PaintStyleCropSize, t('adjustments.effects.paintStyleCropSize'), cropSize, 40, 10)}
          {slider(
            Effect.PaintStyleDetail,
            t('adjustments.effects.paintStyleDetail'),
            adjustments.paintStyleDetail ?? 0,
            0,
          )}
        </>
      )}
    </div>
  );
}
