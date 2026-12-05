import { describe, expect, it } from 'vitest';
import { countActiveRules, matchGroups, matchRule, type ColumnValue, type FilterGroup } from './columnFilter';

type Row = Record<string, ColumnValue>;
const valueOf = (row: Row, col: string) => row[col] ?? { text: '' };
const house: Row = { genre: { text: 'House' }, bpm: { text: '124', num: 124 }, title: { text: 'One' } };
const techno: Row = { genre: { text: 'Techno' }, bpm: { text: '135', num: 135 }, title: { text: 'Two' } };

describe('column filter', () => {
    /// R-037: in the Library an "or" group holding one filled rule and one blank rule matched every
    /// track (the blank rule counted as a match)
    it('r037_a_blank_rule_in_an_or_group_is_ignored', () => {
        const groups: FilterGroup[] = [{ match: 'or', rules: [
            { column: 'genre', op: 'contains', value: 'house' },
            { column: 'title', op: 'contains', value: '' },
        ] }];
        expect(matchGroups(house, groups, 'and', valueOf)).toBe(true);
        expect(matchGroups(techno, groups, 'and', valueOf)).toBe(false);
    });

    it('no_active_rule_matches_everything', () => {
        const groups: FilterGroup[] = [{ match: 'and', rules: [{ column: 'genre', op: 'contains', value: ' ' }] }];
        expect(countActiveRules(groups)).toBe(0);
        expect(matchGroups(techno, groups, 'and', valueOf)).toBe(true);
    });

    it('groups_combine_with_and_or_or', () => {
        const groups: FilterGroup[] = [
            { match: 'and', rules: [{ column: 'genre', op: 'equals', value: 'house' }] },
            { match: 'and', rules: [{ column: 'bpm', op: 'gt', value: '130' }] },
        ];
        expect(matchGroups(house, groups, 'and', valueOf)).toBe(false);
        expect(matchGroups(house, groups, 'or', valueOf)).toBe(true);
        expect(matchGroups(techno, groups, 'or', valueOf)).toBe(true);
    });

    it('text_operators', () => {
        const v = { text: 'Deep House' };
        expect(matchRule(v, { column: '', op: 'contains', value: 'house' })).toBe(true);
        expect(matchRule(v, { column: '', op: 'not_contains', value: 'house' })).toBe(false);
        expect(matchRule(v, { column: '', op: 'equals', value: 'deep house' })).toBe(true);
        expect(matchRule(v, { column: '', op: 'not_equals', value: 'deep house' })).toBe(false);
        expect(matchRule({ text: ' ' }, { column: '', op: 'empty', value: '' })).toBe(true);
        expect(matchRule(v, { column: '', op: 'not_empty', value: '' })).toBe(true);
    });

    it('numbers_compare_as_numbers', () => {
        const bpm = { text: '128', num: 127.96 };
        expect(matchRule(bpm, { column: '', op: 'equals', value: '128' })).toBe(true);
        expect(matchRule(bpm, { column: '', op: 'gt', value: '100' })).toBe(true);
        expect(matchRule(bpm, { column: '', op: 'lt', value: '100' })).toBe(false);
        expect(matchRule(bpm, { column: '', op: 'between', value: '120-130' })).toBe(true);
        expect(matchRule(bpm, { column: '', op: 'between', value: '130–120' })).toBe(true);
        expect(matchRule(bpm, { column: '', op: 'between', value: '100; 110' })).toBe(false);
        // A number written as text still compares
        expect(matchRule({ text: '2019' }, { column: '', op: 'gt', value: '2000' })).toBe(true);
        // No number to compare: no match
        expect(matchRule({ text: '' }, { column: '', op: 'gt', value: '1' })).toBe(false);
    });

    it('an_incomplete_number_rule_is_ignored', () => {
        const bpm = { text: '128', num: 128 };
        expect(matchRule(bpm, { column: '', op: 'gt', value: 'abc' })).toBe(true);
        expect(matchRule(bpm, { column: '', op: 'between', value: '120' })).toBe(true);
    });
});
