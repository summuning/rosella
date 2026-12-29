export const TYPES: readonly [
  "plain", "comment", "string", "number", "keyword",
  "type", "function", "constant", "operator"
];
export type TokenType = (typeof TYPES)[number];

export interface Span {
  type: TokenType;
  /** Inclusive UTF-16 offset into the source string. */
  start: number;
  /** Exclusive UTF-16 offset into the source string. */
  end: number;
}

/** The first call sets the options. Async calls initialize automatically with defaults. */
export function init(options?: {
  /** Save a snapshot for faster edits. Defaults to true. */
  incremental?: boolean;
}): Promise<void>;
/** Return consecutive spans covering the source. */
export function parse(code: string): Promise<Span[]>;
/** Like parse(), after awaiting init(). */
export function parseSync(code: string): Span[];
/** Return escaped HTML for the contents of a code element. */
export function highlight(code: string): Promise<string>;
/** Like highlight(), after awaiting init(). */
export function highlightSync(code: string): string;
