// The example statements the SQL view offers for each transaction set, as data; an engine test runs
// each over a file of its set, shown and masked, so they stay true to the tables read_x12 gives.

/** One example: its label on the button, and the statement it puts in the editor. */
export interface Example {
  readonly label: string;
  readonly statement: string;
}

const OF_AN_835: readonly Example[] = [
  {
    label: 'Claims and their payment',
    statement: 'SELECT claim_id, claim_status, charge_amount, payment_amount,\n       charge_amount - payment_amount AS unpaid\nFROM claims\nORDER BY unpaid DESC',
  },
  {
    label: 'Adjustments by reason',
    statement: 'SELECT group_code, reason_code, count(*) AS adjustments, sum(amount) AS total\nFROM adjustments\nGROUP BY ALL\nORDER BY total DESC',
  },
];

const OF_AN_837: readonly Example[] = [
  {
    label: 'Claims and their charge',
    statement: 'SELECT segment, claim_information_clm01 AS claim_id,\n       claim_information_clm02 AS charge_amount\nFROM "2300"\nORDER BY charge_amount DESC',
  },
  {
    label: 'Service lines and their claim',
    statement:
      'SELECT s.segment, c.claim_information_clm01 AS claim_id,\n       s.professional_service_sv101_02 AS procedure_code,\n       s.professional_service_sv102 AS charge_amount\nFROM "2400" AS s\nJOIN "2300" AS c ON s."2300" = c."row"\nORDER BY s.segment',
  },
];

// It reads only tables every set has.
const OF_ANY_SET: Example = {
  label: 'Segments with diagnostics',
  statement: 'SELECT d.segment, s.id, d.level, d.rule, d.datum\nFROM diagnostics AS d\nJOIN segments AS s USING (segment)\nORDER BY d.segment',
};

const BY_SET: ReadonlyMap<string, readonly Example[]> = new Map([['835', OF_AN_835], ['837', OF_AN_837]]);

/** The examples for a file of `transactionSet`; the first is the statement the editor starts with. */
export const examplesOf = (transactionSet: string): readonly [Example, ...Example[]] => {
  const [first, ...rest] = BY_SET.get(transactionSet) ?? [];
  return first === undefined ? [OF_ANY_SET] : [first, ...rest, OF_ANY_SET];
};
