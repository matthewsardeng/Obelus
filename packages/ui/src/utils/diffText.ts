import type { CriticalFinding, FindingKind } from '../contracts';

/** Underline filter tabs surfaced in the Critical Value Radar popover. */
export type RadarTab = 'all' | 'values' | 'negations' | 'marks';

/** Word-level inline diff token emitted by {@link diffWords}. */
export interface DiffToken {
  type: 'equal' | 'removed' | 'added';
  text: string;
}

/** Counts of Critical Value Radar findings grouped by tab. */
export interface RadarCounts {
  all: number;
  values: number;
  negations: number;
  marks: number;
}

const MAX_LCS_TOKENS = 400;

/** Returns whether a finding belongs to the numeric/date/term value category. */
export function isValueFinding(kind: FindingKind): boolean {
  return (
    kind === 'currency' ||
    kind === 'payment_term' ||
    kind === 'date' ||
    kind === 'percentage'
  );
}

/** Formats a `FindingKind` as a concise UI label. */
export function formatFindingKind(kind: FindingKind): string {
  switch (kind) {
    case 'currency':
      return 'Currency';
    case 'payment_term':
      return 'Payment Term';
    case 'date':
      return 'Date';
    case 'percentage':
      return 'Percentage';
    case 'negation_flip':
      return 'Negation Flip';
    case 'signature_stamp':
      return 'Signature & Stamp';
  }
}

/** Computes counts for each Radar underline tab. */
export function countFindings(findings: readonly CriticalFinding[]): RadarCounts {
  let values = 0;
  let negations = 0;
  let marks = 0;
  for (const finding of findings) {
    if (isValueFinding(finding.kind)) {
      values += 1;
    } else if (finding.kind === 'negation_flip') {
      negations += 1;
    } else if (finding.kind === 'signature_stamp') {
      marks += 1;
    }
  }
  return {
    all: findings.length,
    values,
    negations,
    marks,
  };
}

/** Filters Critical Value Radar findings according to the active underline tab. */
export function filterFindings(
  findings: readonly CriticalFinding[],
  tab: RadarTab,
): CriticalFinding[] {
  if (tab === 'all') {
    return [...findings];
  }
  return findings.filter((finding) => {
    if (tab === 'values') {
      return isValueFinding(finding.kind);
    }
    if (tab === 'negations') {
      return finding.kind === 'negation_flip';
    }
    return finding.kind === 'signature_stamp';
  });
}

function tokenizeWords(text: string): string[] {
  const trimmed = text.trim();
  return trimmed.length === 0 ? [] : trimmed.split(/\s+/);
}

/**
 * Computes a deterministic word-level diff using LCS with a prefix/suffix
 * linear fallback for very long paragraphs.
 */
export function diffWords(before: string, after: string): DiffToken[] {
  const a = tokenizeWords(before);
  const b = tokenizeWords(after);
  if (a.length === 0 && b.length === 0) {
    return [];
  }
  if (before === after) {
    return [{ type: 'equal', text: a.join(' ') }];
  }

  let prefix = 0;
  while (prefix < a.length && prefix < b.length && a[prefix] === b[prefix]) {
    prefix += 1;
  }

  let suffix = 0;
  while (
    suffix < a.length - prefix &&
    suffix < b.length - prefix &&
    a[a.length - 1 - suffix] === b[b.length - 1 - suffix]
  ) {
    suffix += 1;
  }

  const midA = a.slice(prefix, a.length - suffix);
  const midB = b.slice(prefix, b.length - suffix);
  const raw: DiffToken[] = [];

  for (let i = 0; i < prefix; i += 1) {
    raw.push({ type: 'equal', text: a[i] });
  }

  if (midA.length * midB.length > MAX_LCS_TOKENS * MAX_LCS_TOKENS) {
    for (const tok of midA) {
      raw.push({ type: 'removed', text: tok });
    }
    for (const tok of midB) {
      raw.push({ type: 'added', text: tok });
    }
  } else {
    const n = midA.length;
    const m = midB.length;
    const dp: Uint16Array[] = Array.from({ length: n + 1 }, () => new Uint16Array(m + 1));

    for (let i = n - 1; i >= 0; i -= 1) {
      for (let j = m - 1; j >= 0; j -= 1) {
        if (midA[i] === midB[j]) {
          dp[i][j] = dp[i + 1][j + 1] + 1;
        } else {
          dp[i][j] = Math.max(dp[i + 1][j], dp[i][j + 1]);
        }
      }
    }

    let i = 0;
    let j = 0;
    while (i < n && j < m) {
      if (midA[i] === midB[j]) {
        raw.push({ type: 'equal', text: midA[i] });
        i += 1;
        j += 1;
      } else if (dp[i + 1][j] >= dp[i][j + 1]) {
        raw.push({ type: 'removed', text: midA[i] });
        i += 1;
      } else {
        raw.push({ type: 'added', text: midB[j] });
        j += 1;
      }
    }
    while (i < n) {
      raw.push({ type: 'removed', text: midA[i] });
      i += 1;
    }
    while (j < m) {
      raw.push({ type: 'added', text: midB[j] });
      j += 1;
    }
  }

  for (let i = a.length - suffix; i < a.length; i += 1) {
    raw.push({ type: 'equal', text: a[i] });
  }

  const merged: DiffToken[] = [];
  for (const token of raw) {
    const prev = merged[merged.length - 1];
    if (prev && prev.type === token.type) {
      prev.text = `${prev.text} ${token.text}`;
    } else {
      merged.push({ ...token });
    }
  }
  return merged;
}

/** Shortens a SHA-256 hex digest for compact table display. */
export function truncateSha(sha: string): string {
  if (sha.length <= 18) {
    return sha;
  }
  return `${sha.slice(0, 8)}...${sha.slice(-8)}`;
}
