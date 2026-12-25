import type { AuditDossierInput } from '../contracts';
import { countFindings, formatFindingKind } from './diffText';

const TWIN_LEAVES_PRINT_SVG =
  '<svg width="18" height="18" viewBox="0 0 32 32" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">' +
  '<rect x="10.5" y="4" width="16.5" height="20" rx="3.4" fill="#0F172A" fill-opacity="0.30"/>' +
  '<path fill-rule="evenodd" clip-rule="evenodd" d="M8.4 8H17.3C17.1 8.5 17 9 17 9.6C17 12.64 19.46 15.1 22.5 15.1V24.6C22.5 26.48 20.98 28 19.1 28H8.4C6.52 28 5 26.48 5 24.6V11.4C5 9.52 6.52 8 8.4 8Z" fill="#0F172A"/>' +
  '<polygon points="22.8,5.6 26.6,9.4 22.8,13.2 19,9.4" fill="#0F172A"/>' +
  '</svg>';

/** Escapes untrusted document text before injecting into HTML markup. */
export function escapeHtml(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;');
}

function bytesToBase64(bytes: readonly number[]): string {
  let binary = '';
  for (let i = 0; i < bytes.length; i += 1) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary);
}

/**
 * Renders a standalone offline printable A4 verification dossier HTML string.
 * Contains zero external URLs and escapes all untrusted document text.
 */
export function buildAuditDossierHtml(input: AuditDossierInput): string {
  const { report } = input;
  const counts = countFindings(report.findings);
  const pagesCompared = Math.max(
    report.pages.length,
    report.file_a.page_count,
    report.file_b.page_count,
    1,
  );
  const dateShort = escapeHtml(input.generated_at.split('T')[0] ?? input.generated_at);

  const rowsHtml =
    report.findings.length === 0
      ? '<tr><td colspan="4" class="empty">No critical deltas detected.</td></tr>'
      : report.findings
          .map((f) => {
            const loc = f.section ? `p.${f.page} ${f.section}` : `p.${f.page}`;
            return (
              '<tr>' +
              `<td class="mono">${escapeHtml(loc)}</td>` +
              `<td>${escapeHtml(formatFindingKind(f.kind))}</td>` +
              `<td class="del mono">${escapeHtml(f.before)}</td>` +
              `<td class="add mono">${escapeHtml(f.after)}</td>` +
              '</tr>'
            );
          })
          .join('');

  const cropsHtml =
    input.proof_crops.length === 0
      ? '<p class="empty">No cropped visual proof regions attached.</p>'
      : input.proof_crops
          .slice(0, 6)
          .map((crop) => {
            const a = crop.crop_a_png
              ? `<div class="crop-box"><span class="tag">Original</span><img alt="Original region" src="data:image/png;base64,${bytesToBase64(crop.crop_a_png)}" /></div>`
              : '';
            const b = crop.crop_b_png
              ? `<div class="crop-box"><span class="tag">Returned</span><img alt="Returned region" src="data:image/png;base64,${bytesToBase64(crop.crop_b_png)}" /></div>`
              : '';
            return `<figure class="crop-card"><div class="crop-pair">${a}${b}</div><figcaption>${escapeHtml(crop.caption)}</figcaption></figure>`;
          })
          .join('');

  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Obelus Verification Dossier ${escapeHtml(input.dossier_id)}</title>
  <style>
    @page { size: A4; margin: 0; }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    html, body { background: #F1F5F9; color: #0F172A; font-family: system-ui, -apple-system, sans-serif; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
    .page { width: 794px; min-height: 1123px; margin: 24px auto; padding: 44px 52px 36px; background: #FFFFFF; display: flex; flex-direction: column; gap: 20px; }
    @media print { html, body { background: #FFFFFF; } .page { margin: 0; width: 794px; min-height: 1123px; } }
    header { display: flex; justify-content: space-between; align-items: center; padding-bottom: 14px; border-bottom: 1px solid #E2E8F0; }
    .brand { display: flex; align-items: center; gap: 8px; font-size: 15px; font-weight: 600; letter-spacing: -0.02em; }
    dl { display: grid; grid-template-columns: auto auto; column-gap: 14px; row-gap: 2px; font-size: 11px; color: #475569; }
    dd { font-family: ui-monospace, Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; color: #0F172A; text-align: right; }
    h1 { font-size: 26px; font-weight: 700; letter-spacing: -0.03em; line-height: 1.15; }
    .lede { margin-top: 6px; font-size: 12px; color: #475569; max-width: 60ch; line-height: 1.5; }
    .stats { display: grid; grid-template-columns: repeat(4, 1fr); border-top: 1.5px solid #0F172A; border-bottom: 1px solid #E2E8F0; padding: 12px 0; }
    .stat-num { font-family: ui-monospace, Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; font-size: 20px; font-weight: 600; }
    .stat-label { font-size: 10px; letter-spacing: 0.06em; text-transform: uppercase; color: #475569; margin-top: 2px; }
    h2 { font-size: 11px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; margin-bottom: 8px; display: flex; align-items: center; gap: 6px; }
    .num { color: #0B7A6E; font-family: ui-monospace, Menlo, Consolas, monospace; }
    table { width: 100%; border-collapse: collapse; font-size: 11px; }
    th { text-align: left; padding: 6px 8px; border-bottom: 1px solid #CBD5E1; color: #475569; font-weight: 600; }
    td { padding: 7px 8px; border-bottom: 1px solid #E2E8F0; vertical-align: top; }
    .mono { font-family: ui-monospace, Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; }
    .del { color: #991B1B; }
    .add { color: #166534; }
    .empty { color: #475569; font-size: 11px; padding: 8px 0; }
    .crop-card { border: 1px solid #E2E8F0; border-radius: 6px; padding: 8px; background: #F9FAFC; margin-bottom: 8px; }
    .crop-pair { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
    .crop-box { background: #FFFFFF; border: 1px solid #E2E8F0; border-radius: 4px; padding: 6px; }
    .tag { display: block; font-size: 9px; font-weight: 600; letter-spacing: 0.05em; text-transform: uppercase; color: #475569; margin-bottom: 4px; }
    .crop-box img { display: block; max-width: 100%; max-height: 92px; object-fit: contain; }
    figcaption { margin-top: 6px; font-size: 10.5px; color: #334155; }
    .digests { background: #0F172A; color: #F4F4F6; border-radius: 6px; padding: 12px 14px; font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 10px; line-height: 1.65; word-break: break-all; }
    footer { margin-top: auto; padding-top: 12px; border-top: 1px solid #E2E8F0; display: flex; justify-content: space-between; font-size: 10.5px; color: #475569; font-variant-numeric: tabular-nums; }
  </style>
</head>
<body>
  <article class="page">
    <header>
      <div class="brand">${TWIN_LEAVES_PRINT_SVG}<span>Obelus Verification Dossier</span></div>
      <dl>
        <dt>Document</dt><dd>${escapeHtml(input.dossier_id)}</dd>
        <dt>Date</dt><dd>${dateShort}</dd>
        <dt>Pages</dt><dd>${pagesCompared} compared</dd>
      </dl>
    </header>
    <section>
      <h1>Document Delta &amp; Integrity Report</h1>
      <p class="lede">Deterministic comparison of baseline document against returned copy.</p>
    </section>
    <section class="stats" aria-label="Summary metrics">
      <div><div class="stat-num">${counts.all}</div><div class="stat-label">Critical</div></div>
      <div><div class="stat-num">${counts.values}</div><div class="stat-label">Values</div></div>
      <div><div class="stat-num">${counts.negations}</div><div class="stat-label">Negations</div></div>
      <div><div class="stat-num">${counts.marks}</div><div class="stat-label">Marks</div></div>
    </section>
    <section>
      <h2><span class="num">[1]</span> Critical Value Deltas</h2>
      <table>
        <thead><tr><th>Loc</th><th>Category</th><th>Original</th><th>Returned</th></tr></thead>
        <tbody>${rowsHtml}</tbody>
      </table>
    </section>
    <section>
      <h2><span class="num">[2]</span> Cropped Visual Proof</h2>
      ${cropsHtml}
    </section>
    <section>
      <h2><span class="num">[3]</span> Source File Digests (SHA-256)</h2>
      <div class="digests">
        <div>A ${escapeHtml(report.file_a.name)} ${escapeHtml(report.file_a.sha256)}</div>
        <div>B ${escapeHtml(report.file_b.name)} ${escapeHtml(report.file_b.sha256)}</div>
      </div>
    </section>
    <footer>
      <span>Obelus Audit Report</span>
      <span>Schema v${report.schema_version}</span>
      <span>Page 1 / 1</span>
    </footer>
  </article>
</body>
</html>`;
}
