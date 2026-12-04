import json from '../grammar.js';

export default grammar(json, {
  name: 'jsonc',

  rules: {
    object: $ => seq('{', optional(seq($.pair, repeat(seq(',', $.pair)), optional(','))), '}'),
    array: $ => seq('[', optional(seq($._value, repeat(seq(',', $._value)), optional(','))), ']'),
  },
});
