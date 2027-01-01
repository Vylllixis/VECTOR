/** Notes de version, lues comme du texte : rien de ce qui vient de GitHub n'est interprété comme une page. */
export interface Part { text: string; kind: 'plain' | 'strong' | 'code' }
export type Block = { kind: 'title' | 'text'; parts: Part[] } | { kind: 'list'; items: Part[][] };

const LINK = /\[([^\]]+)\]\([^)]*\)/g;
/** Gras, code et liens, dont seul le texte est gardé. */
export function inline(s: string): Part[] {
  const out: Part[] = [];
  for (const m of s.replace(LINK, '$1').matchAll(/\*\*(.+?)\*\*|`([^`]+)`|[^*`]+|[*`]/g)) {
    const [text, strong, code] = m;
    const last = out.at(-1);
    if (strong) out.push({ text: strong, kind: 'strong' });
    else if (code) out.push({ text: code, kind: 'code' });
    else if (last?.kind === 'plain') last.text += text;
    else out.push({ text, kind: 'plain' });
  }
  return out;
}

/** S'arrête aux sections « ## » : sur GitHub, la suite explique l'installation, que VECTOR fait ici lui-même. */
export function blocks(md: string): Block[] {
  const out: { kind: 'title' | 'text' | 'list'; lines: string[] }[] = [];
  let gap = true;
  for (const raw of md.replace(/\r/g, '').split('\n')) {
    const line = raw.trim();
    if (line.startsWith('## ')) break;
    const last = out.at(-1);
    if (!line) gap = true;
    else if (line.startsWith('### ')) out.push({ kind: 'title', lines: [line.slice(4)] });
    else if (/^[-*] /.test(line)) {
      if (last?.kind === 'list') last.lines.push(line.slice(2));
      else out.push({ kind: 'list', lines: [line.slice(2)] });
    } else if (last && !gap && last.kind !== 'title') last.lines.push(`${last.lines.pop()} ${line}`);
    else out.push({ kind: 'text', lines: [line] });
    if (line) gap = false;
  }
  return out.map((b) => (b.kind === 'list' ? { kind: b.kind, items: b.lines.map(inline) } : { kind: b.kind, parts: inline(b.lines[0] ?? '') }));
}

export interface Version { version: string; date: string; blocks: Block[] }
/** Versions publiées de CHANGELOG.md, de la plus récente à la plus ancienne. */
export function versions(changelog: string): Version[] {
  return changelog
    .replace(/\r/g, '')
    .split(/^(?=## \[)/m)
    .flatMap((part) => {
      const m = /^## \[(\d+\.\d+\.\d+)\] - (\d{4}-\d{2}-\d{2})\n/.exec(part);
      return m?.[1] && m[2] ? [{ version: m[1], date: m[2], blocks: blocks(part.slice(m[0].length).replace(/^\[[^\]]+\]: .*$/gm, '')) }] : [];
    });
}
