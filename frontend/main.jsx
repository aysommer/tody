import { createResource, createSignal, For, Show } from "solid-js";
import { render } from "solid-js/web";
import "./style.css";

/** @typedef {{id: number, title: string}} Task */

/**
 * Fetch the checklist from the same origin as the page.
 *
 * @returns {Promise<Task[]>} Tasks in display order.
 * @throws {Error} If the server responds with an unsuccessful status.
 */
async function loadTasks() {
  const response = await fetch("/api/tasks");
  if (!response.ok) throw new Error(response.statusText);
  return response.json();
}

/**
 * Keep progress in this tab until the user reloads the page.
 *
 * @returns {import("solid-js").JSX.Element} The checklist or its loading or error state.
 */
function App() {
  const [tasks, { refetch }] = createResource(loadTasks);
  const [done, setDone] = createSignal(0);

  /**
   * Adjust the counter when a task is checked or unchecked.
   *
   * @param {Event & {currentTarget: HTMLInputElement}} event - Checkbox change event.
   */
  function updateProgress(event) {
    setDone(done() + (event.currentTarget.checked ? 1 : -1));
  }

  /** Retry the request without passing the click event to Solid. */
  function retry() {
    refetch();
  }

  /**
   * Render a checkbox with the task title as its accessible name.
   *
   * @param {Task} task - Entry from the API.
   * @returns {import("solid-js").JSX.Element} One checklist row.
   */
  function renderTask(task) {
    return (
      <li>
        <label>
          <input type="checkbox" onChange={updateProgress} />
          <span>{task.title}</span>
        </label>
      </li>
    );
  }

  /**
   * Show progress once Solid has resolved the task request.
   *
   * @param {import("solid-js").Accessor<Task[]>} list - Solid accessor for the loaded tasks.
   * @returns {import("solid-js").JSX.Element} Progress indicators and task rows.
   */
  function renderList(list) {
    return (
      <>
        <section aria-live="polite">
          {done()} of {list().length} completed
          <progress value={done()} max={list().length} aria-label="Completed" />
        </section>
        <ul><For each={list()}>{renderTask}</For></ul>
      </>
    );
  }

  return (
    <main>
      <header>
        <h1>My tasks</h1>
        <svg viewBox="0 0 165 80" aria-hidden="true">
          <path stroke-dasharray="4 5" d="M3 47C33 83 92 61 74 42S44 80 114 37"/>
          <path fill="#dbe5ff" d="M104 27L159 6L139 58L125 41L117 49L117 34Z"/>
          <path d="M117 34L159 6L125 41M117 49L125 41"/>
        </svg>
      </header>
      <Show when={!tasks.error} fallback={
        <p>Could not load tasks. <button onClick={retry}>Retry</button></p>
      }>
        <Show when={tasks()} fallback={<p>Loading tasks…</p>}>
          {renderList}
        </Show>
      </Show>
    </main>
  );
}

render(App, document.getElementById("app"));
