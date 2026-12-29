import { createResource, createSignal, For, Show } from "solid-js";
import { render } from "solid-js/web";
import "./style.css";

import type { Accessor, JSX } from "solid-js";
import { createTask, loadTasks, type Task } from "./api";

function App(): JSX.Element {
  const [tasks, { refetch, mutate }] = createResource(loadTasks);
  const [saving, setSaving] = createSignal(false);
  const [message, setMessage] = createSignal("");
  let input!: HTMLInputElement;

  async function addTask(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (saving()) return;
    const title = input.value.trim();
    if (!title) {
      setMessage("Enter a task title.");
      input.focus();
      return;
    }
    setMessage("");
    setSaving(true);
    try {
      const task = await createTask({ title });
      mutate([...(tasks() ?? []), task]);
      input.value = "";
      setMessage("Task added.");
    } catch {
      setMessage("Could not save the task. Please try again.");
    } finally {
      setSaving(false);
      input.focus();
    }
  }

  const [done, setDone] = createSignal(0);

  function updateProgress(event: Event & { currentTarget: HTMLInputElement }): void {
    setDone(done() + (event.currentTarget.checked ? 1 : -1));
  }

  function retry(): void {
    refetch();
  }

  function renderTask(task: Task): JSX.Element {
    return (
      <li>
        <label>
          <input type="checkbox" onChange={updateProgress} />
          <span>{task.title}</span>
        </label>
      </li>
    );
  }

  function renderList(list: Accessor<Task[]>): JSX.Element {
    return (
      <>
        <section aria-live="polite">
          {done()} of {list().length} completed
          <progress value={done()} max={list().length} aria-label="Completed" />
        </section>
        <form onSubmit={addTask}>
          <input ref={input} type="text" aria-label="New task" placeholder="What needs doing?"
            maxLength={200} required readOnly={saving()} />
          <button type="submit" disabled={saving()}>{saving() ? "Saving…" : "Add task"}</button>
        </form>
        <div role="status">{message()}</div>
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

const root = document.getElementById("app");
if (!root) throw new Error("Missing app container");
render(App, root);
