import { createSignal, onCleanup } from "solid-js";

type GripEvent = PointerEvent & { currentTarget: HTMLButtonElement };

export function useReorder(move: (from: number, to: number) => void) {
  const [source, setSource] = createSignal<number>();
  const [target, setTarget] = createSignal<number>();
  let y = 0;
  let frame = 0;

  function reset(): void {
    cancelAnimationFrame(frame);
    setSource(undefined);
    setTarget(undefined);
  }
  onCleanup(reset);

  function track(): void {
    const rows = document.querySelectorAll<HTMLElement>("[data-task]");
    const index = Array.from(rows).findIndex(row => row.getBoundingClientRect().bottom > y);
    setTarget(index < 0 ? rows.length - 1 : index);
    const scroll = y < 48 ? -10 : y > window.innerHeight - 48 ? 10 : 0;
    if (scroll) window.scrollBy(0, scroll);
    frame = requestAnimationFrame(track);
  }

  function start(event: GripEvent, index: number): void {
    if (!event.isPrimary || event.button !== 0 || source() !== undefined) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    y = event.clientY;
    setSource(index);
    track();
  }

  function drag(event: GripEvent): void {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) y = event.clientY;
  }

  function drop(event: GripEvent): void {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const from = source();
    cancelAnimationFrame(frame);
    y = event.clientY;
    track();
    const to = target();
    reset();
    if (from !== undefined && to !== undefined) move(from, to);
  }

  return { source, target, start, drag, drop, reset };
}
