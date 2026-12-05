// Grouped column filters of the Library and the Tag view (6.2): rules grouped with and/or, the
// groups combined with and/or. One implementation for both screens (R-037).

export type FilterOp = 'contains' | 'not_contains' | 'equals' | 'not_equals' | 'empty' | 'not_empty' | 'gt' | 'lt' | 'between';

export const FILTER_OPS: FilterOp[] = ['contains', 'not_contains', 'equals', 'not_equals', 'empty', 'not_empty', 'gt', 'lt', 'between'];

export interface FilterRule {
    column: string;
    op: FilterOp;
    value: string;
}

export interface FilterGroup {
    match: 'and' | 'or';
    rules: FilterRule[];
}

/** A column's value: its text, and its number when it is numeric */
export type ColumnValue = { text: string; num?: number };

/** The filter a screen starts with */
export function defaultFilterGroups(): FilterGroup[] {
    return [{ match: 'and', rules: [{ column: 'genre', op: 'contains', value: '' }] }];
}

/** A rule with nothing typed yet (other than empty / not empty) filters nothing */
export function isActiveRule(r: FilterRule): boolean {
    return r.op === 'empty' || r.op === 'not_empty' || r.value.trim() !== '';
}

export function countActiveRules(groups: FilterGroup[]): number {
    return groups.reduce((acc, g) => acc + g.rules.filter(isActiveRule).length, 0);
}

function parseNumber(s: string): number {
    const t = s.trim();
    return t === '' ? NaN : Number(t);
}

/** Does `value` pass `rule`? An inactive or incomplete rule passes everything. */
export function matchRule(value: ColumnValue, rule: FilterRule): boolean {
    const val = rule.value.trim();
    if (!isActiveRule(rule)) return true;
    const { text } = value;
    const lowerText = text.toLowerCase();
    const lowerVal = val.toLowerCase();
    // The number to compare: the column's own, or its text read as a number
    const num = value.num ?? parseFloat(text);

    switch (rule.op) {
        case 'empty': return text.trim() === '';
        case 'not_empty': return text.trim() !== '';
        case 'contains': return lowerText.includes(lowerVal);
        case 'not_contains': return !lowerText.includes(lowerVal);
        // "128" equals a BPM of 127.96 shown as 128, and also the number 128
        case 'equals': return lowerText === lowerVal || (value.num !== undefined && value.num === parseNumber(val));
        case 'not_equals': return !(lowerText === lowerVal || (value.num !== undefined && value.num === parseNumber(val)));
        case 'gt':
        case 'lt': {
            const target = parseNumber(val);
            if (!Number.isFinite(target)) return true;
            if (Number.isNaN(num)) return false;
            return rule.op === 'gt' ? num > target : num < target;
        }
        case 'between': {
            const parts = val.split(/[-–,;]+/).map(parseNumber).filter(Number.isFinite);
            if (parts.length < 2) return true;
            if (Number.isNaN(num)) return false;
            return num >= Math.min(parts[0], parts[1]) && num <= Math.max(parts[0], parts[1]);
        }
        default: return true;
    }
}

/** Does `item` pass the groups? Only active rules count, and groups without any are skipped. */
export function matchGroups<T>(
    item: T,
    groups: FilterGroup[],
    combinator: 'and' | 'or',
    valueOf: (item: T, column: string) => ColumnValue,
): boolean {
    const active = groups
        .map(g => ({ match: g.match, rules: g.rules.filter(isActiveRule) }))
        .filter(g => g.rules.length > 0);
    if (active.length === 0) return true;
    const evalGroup = (g: FilterGroup) => g.match === 'and'
        ? g.rules.every(r => matchRule(valueOf(item, r.column), r))
        : g.rules.some(r => matchRule(valueOf(item, r.column), r));
    return combinator === 'and' ? active.every(evalGroup) : active.some(evalGroup);
}
