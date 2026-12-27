// The segment detail as data: the ruler's pieces and the elements table's rows from one decoded
// segment, and which piece is pointed at, shared by both.
import type { RulerMark, RulerPart, RulerPiece } from '../../../components/ox-segment-ruler/ox-segment-ruler.ts';
import type { ComponentDetail, ElementDetail, ElementName, HiddenComponent, SegmentDetail } from '../../../engine/index.ts';
import type { Selection } from '../../selection.ts';

export type ShownDetail = Extract<SegmentDetail, { readonly kind: 'shown' }>;

/** The piece pointed at in the line or the table: none, or one element or component by its key. */
export type Pointed = RulerMark;

export const NOT_POINTED: Pointed = { kind: 'none' };

const label = (position: number): string => String(position).padStart(2, '0');
export const elementKey = (element: number): string => String(element);
export const componentKey = (element: number, component: number): string => `${element}.${component}`;

/** Whether `key` is pointed at, itself or through a component of it. */
export const isPointed = (pointed: Pointed, key: string): boolean =>
  pointed.kind === 'piece' && (pointed.key === key || pointed.key.startsWith(`${key}.`));

function partsOf({ position, components }: ElementDetail, delimiter: string): readonly RulerPart[] {
  const simple = components.length === 1;
  const between: readonly RulerPart[] = [{ kind: 'delimiter', text: delimiter }];
  return components.flatMap((component, at): RulerPart[] => [
    ...(at > 0 ? between : []),
    { kind: 'value', key: componentKey(position, component.position), text: component.value, label: simple ? label(position) : `${label(position)}-${component.position}` },
  ]);
}

/** The line's pieces: the identifier, then each element or repetition after the delimiter the line has before it, then the terminator. */
export function piecesOf({ id, line, delimiters, elements }: ShownDetail): readonly RulerPiece[] {
  const name = id.kind === 'named' ? id.id : '';
  return [
    { kind: 'id', text: name },
    ...elements.flatMap((element, at): RulerPiece[] => [
      { kind: 'delimiter', text: line.slice(elements[at - 1]?.end ?? name.length, element.start) },
      { kind: 'element', key: elementKey(element.position), label: label(element.position), parts: partsOf(element, delimiters.component) },
    ]),
    { kind: 'delimiter', text: delimiters.terminator },
  ];
}

/** A cell of the value column: the value, or hidden while masked. */
export type RowValue = { readonly kind: 'shown'; readonly text: string } | { readonly kind: 'hidden' };

/** One row of the elements table: an element or a component of a composite, and what choosing it selects. */
export interface ElementRow {
  readonly key: string;
  readonly label: string;
  readonly name: ElementName;
  readonly value: RowValue;
  readonly level: 'element' | 'component';
  readonly choice: Selection;
}

export type HiddenDetail = Extract<SegmentDetail, { readonly kind: 'hidden' }>;

/** The rows: each element with its whole value, a composite's components after it; masked, no value. */
export function rowsOf(detail: ShownDetail | HiddenDetail): readonly ElementRow[] {
  const { segment } = detail;
  const shown = (text: string): RowValue => (detail.kind === 'shown' ? { kind: 'shown', text } : { kind: 'hidden' });
  const values = (components: readonly (HiddenComponent | ComponentDetail)[]): readonly string[] => components.map((part) => ('value' in part ? part.value : ''));
  const between = detail.kind === 'shown' ? detail.delimiters.component : '';
  return detail.elements.flatMap(({ position, name, components }): ElementRow[] => {
    const element: ElementRow = {
      key: elementKey(position),
      label: label(position),
      name,
      value: shown(values(components).join(between)),
      level: 'element',
      choice: { kind: 'element', segment, element: position },
    };
    if (components.length === 1) return [element];
    return [
      element,
      ...components.map((component): ElementRow => ({
        key: componentKey(position, component.position),
        label: `${label(position)}-${component.position}`,
        name: component.name,
        value: shown('value' in component ? component.value : ''),
        level: 'component',
        choice: { kind: 'component', segment, element: position, component: component.position },
      })),
    ];
  });
}
