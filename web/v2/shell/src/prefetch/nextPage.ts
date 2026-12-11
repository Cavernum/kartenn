import type { Entry, Page } from "@kartenn/sdk";
import type { InfiniteData } from "@tanstack/query-core";
import { shallowRef, toValue, watch, watchEffect, type MaybeRefOrGetter, type Ref } from "vue";

// The next page of a list, read before it is needed (REQ-021-22; design « Préchargement »):
// when the rendered window comes within two screens of the end of the loaded rows.

/** How many screens ahead of the end of the loaded rows the next page is read. */
export const SCREENS_AHEAD = 2;

/**
 * Where the view of a list stands. `end` is the index, among the rows **loaded** (the
 * pages the cache keeps, the first row of the first kept page being 0), after the last
 * rendered row; never an index in the whole list, which would read every page once the
 * cache drops the first ones (`MAX_PAGES`). `size` is the rows of one screen.
 */
export interface ListWindow {
  end: number;
  size: number;
}

/** What `useNextPage` reads of a paged query (`useInfiniteQuery` of `reads.list`). */
export interface PagedList {
  data: Readonly<Ref<InfiniteData<Entry<Page<unknown>>, unknown> | undefined>>;
  hasNextPage: Readonly<Ref<boolean>>;
  isFetching: Readonly<Ref<boolean>>;
  /** The last read of the next page failed: no prefetch until a read succeeds again. */
  isFetchNextPageError: Readonly<Ref<boolean>>;
  /**
   * The list read again was refused: no next page until a read again passes, which would
   * clear the error and the alert that the rows shown were not read again (task 021-11p9).
   */
  isRefetchError?: Readonly<Ref<boolean>>;
  fetchNextPage: () => Promise<unknown>;
}

/** Whether a window `end`, of `size` rows, is within `screens` screens of `loaded` rows. */
export function nearEnd(loaded: number, { end, size }: ListWindow, screens = SCREENS_AHEAD) {
  return size > 0 && loaded - end < screens * size;
}

type Pages = PagedList["data"]["value"];
const loadedOf = (data: Pages) =>
  data?.pages.reduce((count, page) => count + page.data.items.length, 0) ?? 0;

/**
 * The rows dropped at the head of `before` in `now`: the pages kept before the first page
 * of `now` (its cursor among those of `before`), the cache past `MAX_PAGES` (task 021-22f).
 */
export function droppedRows(before: Pages, now: Pages): number {
  if (!before || !now || now.pageParams.length === 0) return 0;
  const at = before.pageParams.indexOf(now.pageParams[0]);
  return at <= 0 ? 0 : loadedOf({ pages: before.pages.slice(0, at), pageParams: [] });
}

/** The rows before the first one kept, by the pages of a list as the cache holds them. */
const offsets = new WeakMap<object, number>();

/**
 * Where the first row of `data` stands in its whole list: the rows of the pages the cache
 * dropped before it (`MAX_PAGES`), 0 for pages never followed by `followHead` (a list read
 * from its first page, or one whose head moved while nothing observed it). The grid counts
 * its rows from it (`rowOffset` of `DataGrid`, task 021-22p).
 */
export function rowOffset(data: Pages): number {
  return (data && offsets.get(data)) ?? 0;
}

/**
 * Keeps the place of the head of `now`, the pages that follow `before`: the first page of a
 * list stands at 0; a head among the pages of `before` stands after the rows dropped before
 * it; the same head (a page read at the end, the list read again from its head) keeps its
 * place; a head unknown to `before` (another list of the cache, shown again) keeps the
 * place it was given when its pages were read.
 */
export function followHead(before: Pages, now: Pages): void {
  if (!now) return;
  const head = now.pageParams[0];
  if (now.pageParams.length === 0 || head === null) offsets.set(now, 0);
  else if (before?.pageParams.includes(head))
    offsets.set(now, rowOffset(before) + droppedRows(before, now));
}

/**
 * Reads the next page of `list` whenever its window nears the end, one page at a time: not
 * while a read of the list is under way, nor after the last page, nor after a failed next
 * page (a refused prefetch is ignored, design « Erreurs ») until the list is read again —
 * the user's « Réessayer », an invalidation, another query.
 *
 * The window counts among the rows the list held when it was given: a page read past
 * `MAX_PAGES` lands with the first one dropped, before the grid gives its window among the
 * rows kept, and that window is moved up by the rows dropped meanwhile. Read as it stood,
 * at the end of the rows before, it would read a page more at once (task 021-22f), which
 * lands under the rows in view, the grid keeping them in their place. Pages that change
 * without a move of their head (a page read at the end, the list read again) leave the
 * window as it stands; and a host that gives no window after its head moved (rows not
 * anchored, the same indexes in view) has the window it gave counted among the rows kept
 * two frames later, so that nothing is held back at the end of the list.
 *
 * It also follows the head of the pages (`followHead`), for `rowOffset` to say where the
 * first row kept stands in the whole list.
 */
export function useNextPage(list: PagedList, view: MaybeRefOrGetter<ListWindow>): void {
  /** The pages of the list when the window was last given. */
  const given = shallowRef<Pages>();
  watch(
    () => toValue(view),
    () => (given.value = list.data.value),
    { immediate: true, flush: "sync" },
  );
  watch(
    () => list.data.value,
    (data, before) => {
      followHead(before, data);
      if (droppedRows(before, data) === 0) {
        given.value = data;
        return;
      }
      // The host's window comes in the frame after its render (`window` of `DataGrid`);
      // none by the next one, the window it gave stands among the rows kept.
      const stale = given.value;
      requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          if (given.value === stale) given.value = list.data.value;
        }),
      );
    },
    { flush: "sync" },
  );
  watchEffect(() => {
    const at = toValue(view);
    if (!list.hasNextPage.value || list.isFetching.value) return;
    if (list.isFetchNextPageError.value || list.isRefetchError?.value) return;
    const data = list.data.value;
    const end = at.end - droppedRows(given.value, data);
    if (nearEnd(loadedOf(data), { end, size: at.size })) void list.fetchNextPage();
  });
}
