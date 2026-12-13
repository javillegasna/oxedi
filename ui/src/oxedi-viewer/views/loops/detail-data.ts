// The segment detail as data: the ruler's pieces and the elements table's rows from one decoded
// segment, and which piece is pointed at, shared by both.
import type { RulerMark, RulerPart, RulerPiece } from '../../../components/ox-segment-ruler/ox-segment-ruler.ts';
import type { ElementDetail, ElementName, SegmentDetail } from '../../../engine/index.ts';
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

/** The line's pieces: the identifier, then each element after its delimiter, then the terminator. */
export function piecesOf({ id, delimiters, elements }: ShownDetail): readonly RulerPiece[] {
  return [
    { kind: 'id', text: id.kind === 'named' ? id.id : '' },
    ...elements.flatMap((element): RulerPiece[] => [
      { kind: 'delimiter', text: delimiters.element },
      { kind: 'element', key: elementKey(element.position), label: label(element.position), parts: partsOf(element, delimiters.component) },
    ]),
    { kind: 'delimiter', text: delimiters.terminator },
  ];
}

/** One row of the elements table: an element or a component of a composite, and what choosing it selects. */
export interface ElementRow {
  readonly key: string;
  readonly label: string;
  readonly name: ElementName;
  readonly value: string;
  readonly level: 'element' | 'component';
  readonly choice: Selection;
}

/** The rows: each element with its whole value, a composite's components after it. */
export function rowsOf({ segment, delimiters, elements }: ShownDetail): readonly ElementRow[] {
  return elements.flatMap(({ position, name, components }): ElementRow[] => {
    const element: ElementRow = {
      key: elementKey(position),
      label: label(position),
      name,
      value: components.map((component) => component.value).join(delimiters.component),
      level: 'element',
      choice: { kind: 'element', segment, element: position },
    };
    if (components.length === 1) return [element];
    return [
      element,
      ...components.map((component): ElementRow => ({
        key: componentKey(position, component.position),
        label: `${label(position)}-${component.position}`,
        name: { kind: 'not-given' },
        value: component.value,
        level: 'component',
        choice: { kind: 'component', segment, element: position, component: component.position },
      })),
    ];
  });
}
