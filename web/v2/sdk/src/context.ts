// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The context offered to the extensions (REQ-007-14, 24): the user, the dated context and
// the language, held once by the single instance of the SDK and pushed by the shell.

/** Types of objects; modules add their own. */
export type ObjectType =
  "entity" | "site" | "domain" | "prefix" | "range" | "address" | (string & {});

/** The object an extension is shown for: its `object` property. */
export interface ObjectRef {
  type: ObjectType;
  id: string;
  href: string;
}

/** The dated context of the URL (W9): `present` when neither date is set. */
export interface TimeContext {
  validAt: string | null;
  asOf: string | null;
  present: boolean;
}

/**
 * The user, as `/v1/me` sums them up. `has` is an aid to show or hide: the server stays
 * the only judge (design « Droits dans l'interface »).
 */
export interface User {
  identity: string;
  name: string | null;
  kind: string;
  has(permission: string): boolean;
}

export type Locale = "fr" | "en";

/**
 * The width class of the frame (spec 020, « Adaptation à la largeur »): `compact` under
 * 600 px, `narrow` from 600, `standard` from 1024, `wide` from 1280. Read by the frame
 * alone; `wide` without one (a test, a mock-up). The same names as `WidthClass` of
 * `@kartenn/ui`, written here too: neither package depends on the other (the shell, which
 * passes one for the other, fails to compile if they part).
 */
export type WidthClass = "compact" | "narrow" | "standard" | "wide";

export interface Context {
  user: User;
  time: TimeContext;
  /** The width class of the frame, beside the period (REQ-021-29, Q-021-36). */
  width: WidthClass;
  locale: Locale;
}

/**
 * Why nothing at all may be written: the view read as known at a past time (`as_of`), or a
 * frame narrower than 1024 px (`narrow`, REQ-021-29, Q-021-12).
 */
export type WriteRefusal = "past" | "narrow";

/**
 * What may be written: at once (in place, applied), to the draft; and when neither, why
 * (`null` when the draft is open: under `valid_at` alone, it is the only way).
 */
export interface WriteGate {
  quickEdit: boolean;
  draft: boolean;
  refused: WriteRefusal | null;
}

/** The width classes under 1024 px, which read but do not write (Q-021-12). */
const READING_ONLY: ReadonlySet<WidthClass> = new Set(["compact", "narrow"]);

/**
 * The gate of writes, the shell's and the plugins' (REQ-021-5, 007/W9; REQ-021-29,
 * Q-021-12, Q-021-36): nothing under `as_of`, the draft included; nothing under 1024 px
 * either (`width`), said after the past (widening the window would not open a date gone);
 * a `valid_at` off the present leaves the draft only. A plugin reads it of
 * `context.get()` before it offers a write, and again when it sends it.
 */
export function writeGate(at: { time: TimeContext; width: WidthClass }): WriteGate {
  if (at.time.asOf !== null) return { quickEdit: false, draft: false, refused: "past" };
  if (READING_ONLY.has(at.width)) {
    return { quickEdit: false, draft: false, refused: "narrow" };
  }
  return { quickEdit: at.time.present, draft: true, refused: null };
}

const ANONYMOUS: User = Object.freeze({
  identity: "",
  name: null,
  kind: "anonymous",
  has: () => false,
});

let current: Readonly<Context> = Object.freeze({
  user: ANONYMOUS,
  time: Object.freeze({ validAt: null, asOf: null, present: true }),
  width: "wide",
  locale: "en",
});

const listeners = new Set<(c: Readonly<Context>) => void>();

/** The context, read at any time or followed by its changes. */
export const context = {
  get(): Readonly<Context> {
    return current;
  },
  /** Called at each change; returns the function that stops listening. */
  subscribe(listener: (c: Readonly<Context>) => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
  },
};

/** What the shell pushes (`@kartenn/sdk/host`): the members that change. */
export interface ContextUpdate {
  user?: User;
  time?: { validAt: string | null; asOf: string | null };
  /** The width class of the frame, at each threshold crossed. */
  width?: WidthClass;
  locale?: Locale;
}

/** Replaces the changed members and notifies the listeners, once per update. */
export function setContext(update: ContextUpdate): void {
  const time = update.time
    ? Object.freeze({
        validAt: update.time.validAt,
        asOf: update.time.asOf,
        present: update.time.validAt === null && update.time.asOf === null,
      })
    : current.time;
  current = Object.freeze({
    user: update.user ? Object.freeze({ ...update.user }) : current.user,
    time,
    width: update.width ?? current.width,
    locale: update.locale ?? current.locale,
  });
  for (const listener of [...listeners]) listener(current);
}

/**
 * Back to the context of a signed-out user (logout, tests). The width stays: the window
 * did not change.
 */
export function resetContext(): void {
  setContext({ user: ANONYMOUS, time: { validAt: null, asOf: null }, locale: "en" });
}
