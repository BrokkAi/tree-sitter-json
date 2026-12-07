import json from '../grammar.js';

export default grammar(json, {
  name: 'jsonc',

  rules: {
    object: $ => seq('{', optional(seq($.pair, repeat(seq(',', $.pair)), optional(','))), '}'),
    array: $ => seq('[', optional(seq($._value, repeat(seq(',', $._value)), optional(','))), ']'),
    // Unicode line separators end comments but are not JSON whitespace.
    comment: _ => token(choice(
      seq('//', /[^\r\n\u2028\u2029]*/),
      seq('/*', /[^*]*\*+([^/*][^*]*\*+)*/, '/'),
    )),
  },
});
