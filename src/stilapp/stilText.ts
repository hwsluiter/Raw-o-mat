// Wording and file names of the Stil-App, kept apart so they can be tested.

export interface StilNote {
  kind: 'ok' | 'warn' | 'bad';
  text: string;
  detail?: string;
}

export const amountLabel = (amount: number) => `${Math.round(amount)} %`;

const slug = (name: string) =>
  name
    .normalize('NFKD')
    .replace(/ß/g, 'ss')
    .replace(/[̀-ͯ]/g, '')
    .replace(/[^A-Za-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 40);

/** `IMGP1234.DNG` + `Dia kräftig` becomes `IMGP1234_Dia-kraftig.jpg`. */
export const outputFileName = (sourceName: string, styleName: string | null) => {
  const dot = sourceName.lastIndexOf('.');
  const stem = (dot > 0 ? sourceName.slice(0, dot) : sourceName) || 'bild';
  const style = styleName ? slug(styleName) : '';
  return `${stem}_${style || 'ohne-Stil'}.jpg`;
};

export const saveMessage = (location: string, name: string): StilNote => {
  if (location === 'sd') {
    return { kind: 'ok', text: `Gespeichert auf der SD-Karte im Kameraordner (DCIM/Camera): ${name}` };
  }
  if (location === 'internal') {
    return {
      kind: 'warn',
      text: `Keine beschreibbare SD-Karte im Handy gefunden. Gespeichert im internen Speicher im Kameraordner (DCIM/Camera): ${name}`,
    };
  }
  return { kind: 'ok', text: `Gespeichert: ${location ? `${location}/` : ''}${name}` };
};
