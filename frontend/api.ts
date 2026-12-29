export interface NewTask {
  title: string;
}

export interface Task extends NewTask {
  id: number;
}

function isTask(value: unknown): value is Task {
  return typeof value === "object" && value !== null &&
    "id" in value && Number.isSafeInteger(value.id) &&
    "title" in value && typeof value.title === "string";
}

export async function loadTasks(): Promise<Task[]> {
  const response = await fetch("/api/tasks");
  if (!response.ok) throw new Error(response.statusText);
  const data: unknown = await response.json();
  if (!Array.isArray(data) || !data.every(isTask)) throw new Error("Invalid task list");
  return data;
}

export async function createTask(task: NewTask): Promise<Task> {
  const response = await fetch("/api/tasks", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(task),
  });
  if (!response.ok) throw new Error(response.statusText);
  const data: unknown = await response.json();
  if (!isTask(data)) throw new Error("Invalid task");
  return data;
}
