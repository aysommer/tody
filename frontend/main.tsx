import { createResource, createSignal, For, Show, type Accessor, type JSX } from "solid-js";
import { render } from "solid-js/web";
import { AccessDenied, canEdit, type Patch, deleteTask, loadTasks, priorities, saveOrder, saveTask, type Task } from "./api";
import { TaskForm } from "./TaskForm";
import { useReorder } from "./reorder";
import "./style.css";

function App(): JSX.Element {
  const [signedIn, setSignedIn] = createSignal(!!sessionStorage.getItem("tody-key"));
  const [error, setError] = createSignal("");
  let input!: HTMLInputElement;

  function signOut(reason = ""): void {
    sessionStorage.removeItem("tody-key");
    setError(reason);
    setSignedIn(false);
  }

  function signIn(event: SubmitEvent): void {
    event.preventDefault();
    sessionStorage.setItem("tody-key", input.value.trim());
    input.value = "";
    setSignedIn(true);
  }

  return (
    <Show when={signedIn()} fallback={
      <main class="login">
        <h1>My tasks</h1>
        <form onSubmit={signIn}>
          <fieldset>
            <label for="key">Access key</label>
            <input id="key" class="title-input" type="password" ref={input}
              required pattern="[a-fA-F0-9]{64}" autocomplete="current-password"
              placeholder="Enter your 64-character key" />
            <button type="submit" class="primary">Sign in</button>
          </fieldset>
        </form>
        <p role="alert">{error()}</p>
      </main>
    }>
      <Checklist signOut={signOut} />
    </Show>
  );
}

function Checklist(props: { signOut: (reason?: string) => void }): JSX.Element {
  const [tasks, { refetch, mutate }] = createResource(async () => {
    try {
      return await loadTasks();
    } catch (error) {
      if (error instanceof AccessDenied) props.signOut(error.message);
      throw error;
    }
  });
  const [busy, setBusy] = createSignal(false);
  const [editing, setEditing] = createSignal<number>();
  const [message, setMessage] = createSignal("");
  const list = () => tasks() ?? [];
  const completed = () => list().filter(task => task.completed).length;
  const reorder = useReorder(move);

  async function change(action: () => Promise<void>): Promise<boolean> {
    if (busy()) return false;
    setBusy(true);
    setMessage("");
    try {
      await action();
      return true;
    } catch (error) {
      if (error instanceof AccessDenied) props.signOut(error.message);
      setMessage(error instanceof Error ? error.message : "Could not save changes.");
      return false;
    } finally {
      setBusy(false);
    }
  }

  function update(task: Task, fields: Patch): Promise<boolean> {
    return change(async () => {
      const changes = Object.fromEntries(
        Object.entries(fields).filter(([name, value]) => task[name as keyof Patch] !== value)
      );
      if (!Object.keys(changes).length) {
        setEditing(undefined);
        return;
      }
      const updated = await saveTask(changes, task);
      mutate(list().map(item => item.id === task.id ? updated : item));
      setEditing(current => current === task.id ? undefined : current);
    });
  }

  function remove(task: Task): void {
    if (!confirm('Delete "' + task.title + '"?')) return;
    void change(async () => {
      await deleteTask(task);
      mutate(list().filter(item => item.id !== task.id));
    });
  }

  function move(from: number, to: number): void {
    if (from === to || to < 0 || to >= list().length) return;
    const next = [...list()];
    const task = next.splice(from, 1)[0];
    if (!task) return;
    next.splice(to, 0, task);
    void change(async () => {
      await saveOrder(list(), next);
      mutate(next);
    }).then(saved => {
      if (saved) document.getElementById("grip-" + task.id)?.focus();
    });
  }

  function renderTask(task: Task, index: Accessor<number>): JSX.Element {
    return (
      <li data-task={task.id} classList={{
        dragging: reorder.source() === index(),
        before: reorder.target() === index() && (reorder.source() ?? 0) > index(),
        after: reorder.target() === index() && (reorder.source() ?? 0) < index(),
      }}>
        <Show when={editing() !== task.id} fallback={
          <TaskForm task={task} busy={busy()} onCancel={() => setEditing(undefined)}
            onSave={fields => update(task, fields)} />
        }>
          <button class="grip" id={"grip-" + task.id} aria-label={"Move " + task.title}
            title="Drag or use the up and down arrow keys" disabled={!canEdit() || busy() || editing() !== undefined}
            onPointerDown={e => reorder.start(e, index())} onPointerMove={reorder.drag}
            onPointerUp={reorder.drop} onLostPointerCapture={reorder.reset}
            onPointerCancel={reorder.reset} onKeyDown={e => {
              if (e.key === "ArrowUp" || e.key === "ArrowDown") {
                e.preventDefault();
                move(index(), index() + (e.key === "ArrowUp" ? -1 : 1));
              }
            }}>
            <svg viewBox="0 0 16 24" aria-hidden="true"><path d="M5 5h.1M11 5h.1M5 12h.1M11 12h.1M5 19h.1M11 19h.1"/></svg>
          </button>
          <label>
            <input type="checkbox" checked={task.completed} disabled={!canEdit() || busy()} onChange={e => {
              const checkbox = e.currentTarget;
              void update(task, { completed: checkbox.checked }).then(saved => {
                if (!saved) checkbox.checked = task.completed;
              });
            }} />
            <span class="title">{task.title}</span>
          </label>
          <div class="meta">
            <Show when={task.due_date}>{date =>
              <time dateTime={date()} classList={{ overdue: !task.completed && new Date(date() + "T23:59:59") < new Date() }}>
                {new Date(date() + "T00:00:00").toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" })}
              </time>
            }</Show>
            <span class={"priority " + task.priority}>{priorities[task.priority]}</span>
          </div>
          <div class="tools" hidden={!canEdit()}>
            <button title="Edit" aria-label={"Edit " + task.title} disabled={!canEdit() || busy() || editing() !== undefined}
              onClick={() => {setMessage(""); setEditing(task.id);}}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m15 5 4 4M4 20l5-1L21 7l-4-4L5 15z"/></svg>
            </button>
            <button class="delete" title="Delete" aria-label={"Delete " + task.title}
              disabled={busy()} onClick={() => remove(task)}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15M10 10v7m4-7v7"/></svg>
            </button>
          </div>
        </Show>
      </li>
    );
  }

  return (
    <main>
      <div class="account"><button onClick={() => props.signOut()}>Sign out</button></div>
      <header>
        <h1>My tasks</h1>
        <svg viewBox="0 0 165 80" aria-hidden="true">
          <path stroke-dasharray="4 5" d="M3 47C33 83 92 61 74 42S44 80 114 37"/>
          <path fill="#dbe5ff" d="M104 27L159 6L139 58L125 41L117 49L117 34Z"/>
          <path d="M117 34L159 6L125 41M117 49L125 41"/>
        </svg>
      </header>
      <Show when={!tasks.error} fallback={
        <p>{tasks.error?.message ?? "Could not load tasks."} <button onClick={() => refetch()}>Retry</button></p>
      }>
        <Show when={tasks()} fallback={<p>Loading tasks…</p>}>
          <section aria-live="polite">
            {completed()} of {list().length} completed
            <progress value={completed()} max={list().length || 1} aria-label="Completed" />
          </section>
          <Show when={canEdit()} fallback={<p>Read-only access</p>}>
          <TaskForm busy={busy()} onSave={fields => change(async () => {
            const saved = await saveTask(fields);
            mutate([...list(), saved]);
          })} />
          </Show>
          <div role="status">{message()}</div>
          <ul><For each={list()} fallback={<li class="empty">No tasks yet.</li>}>{renderTask}</For></ul>
        </Show>
      </Show>
    </main>
  );
}

const root = document.getElementById("app");
if (!root) throw new Error("Missing app container");
render(App, root);
