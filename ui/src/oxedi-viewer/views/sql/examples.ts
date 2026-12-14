// The example statements the SQL view offers, as data; an engine test runs each over a file, shown
// and masked, so they stay true to the tables read_835 gives.

/** One example: its label on the button, and the statement it puts in the editor. */
export interface Example {
  readonly label: string;
  readonly statement: string;
}

export const EXAMPLES: readonly Example[] = [
  {
    label: 'Claims and their payment',
    statement: 'SELECT claim_id, claim_status, charge_amount, payment_amount,\n       charge_amount - payment_amount AS unpaid\nFROM claims\nORDER BY unpaid DESC',
  },
  {
    label: 'Adjustments by reason',
    statement: 'SELECT group_code, reason_code, count(*) AS adjustments, sum(amount) AS total\nFROM adjustments\nGROUP BY ALL\nORDER BY total DESC',
  },
  {
    label: 'Segments with diagnostics',
    statement: 'SELECT d.segment, s.id, d.level, d.rule, d.datum\nFROM diagnostics AS d\nJOIN segments AS s USING (segment)\nORDER BY d.segment',
  },
];
