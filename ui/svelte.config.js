// Syntaxes encore prises en charge par la version figée de Svelte ; à migrer lors d'une montée de version.
const accepted = ['class_directive_deprecated', 'action_deprecated', 'const_tag_deprecated'];
export default { compilerOptions: { runes: true, warningFilter: (w) => !accepted.includes(w.code) } };
