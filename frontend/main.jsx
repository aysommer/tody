import { createResource, createSignal, For, Show } from "solid-js";
import { render } from "solid-js/web";
import "./style.css";

/** Reject HTTP errors so the resource can show the retry button. */
async function loadTasks() {
  const response = await fetch("/api/tasks");
  if (!response.ok) throw new Error(response.statusText);
  return response.json();
}

/** Render the checklist and keep progress only until the page reloads. */
function App() {
  const [tasks, { refetch }] = createResource(loadTasks);
  const [done, setDone] = createSignal(0);

  /** Count changes in both directions when a user revisits a task. */
  function updateProgress(event) {
    setDone(done() + (event.currentTarget.checked ? 1 : -1));
  }

  /** Retry the request without passing the click event to Solid. */
  function retry() {
    refetch();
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
          {/* Read the list only after the request succeeds. */}
          {(list) => <>
            <section aria-live="polite">
              {done()} of {list().length} completed
              <progress value={done()} max={list().length} aria-label="Completed" />
            </section>
            <ul>
              {/* Keep each checkbox paired with its task label. */}
              <For each={list()}>{task =>
                <li>
                  <label>
                    <input type="checkbox" onChange={updateProgress} />
                    <span>{task.title}</span>
                  </label>
                </li>
              }</For>
            </ul>
          </>}
        </Show>
      </Show>
    </main>
  );
}

render(App, document.getElementById("app"));
