import { For, Show, type JSX } from "solid-js";
import { priorities, type Priority, type Task, type TaskFields } from "./api";

interface Props {
  task?: Task;
  busy: boolean;
  onSave: (fields: TaskFields) => Promise<boolean>;
  onCancel?: () => void;
}

export function TaskForm(props: Props): JSX.Element {
  let title!: HTMLInputElement;
  let priority!: HTMLSelectElement;
  let due!: HTMLInputElement;

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const text = title.value.trim();
    if (!text || [...text].length > 200) {
      title.setCustomValidity("Use 1 to 200 characters.");
      title.reportValidity();
      return;
    }
    const saved = await props.onSave({
      title: text,
      priority: priority.value as Priority,
      due_date: due.value || null,
    });
    if (saved && !props.task) {
      title.value = "";
      priority.value = "not_urgent";
      due.value = "";
      title.focus();
    }
  }

  return (
    <form onSubmit={submit} onKeyDown={e => {
      if (e.key === "Escape" && !props.busy) props.onCancel?.();
    }}>
      <fieldset disabled={props.busy}>
        <input ref={title} class="title-input" required type="text"
          aria-label={props.task ? "Task title" : "New task"}
          placeholder="What needs doing?" value={props.task?.title ?? ""}
          onInput={e => e.currentTarget.setCustomValidity("")} />
        <div class="options">
          <input ref={due} aria-label="Due date" title="Due date" type="date"
            min="0001-01-01" max="9999-12-31" value={props.task?.due_date ?? ""} />
          <select ref={priority} aria-label="Priority" title="Priority">
            <For each={Object.entries(priorities)}>{([value, label]) =>
              <option value={value} selected={value === (props.task?.priority ?? "not_urgent")}>{label}</option>
            }</For>
          </select>
          <div class="actions">
            <Show when={props.task}><button type="button" onClick={() => props.onCancel?.()}>Cancel</button></Show>
            <button type="submit" class="primary">{props.task ? "Save" : "+ Add task"}</button>
          </div>
        </div>
      </fieldset>
    </form>
  );
}
