export const priorities = {
  not_urgent: "Not urgent",
  low: "Low",
  medium: "Medium",
  high: "High",
} as const;

export type Priority = keyof typeof priorities;

export interface TaskFields {
  title: string;
  priority: Priority;
  due_date: string | null;
}

export interface Task extends TaskFields {
  id: number;
  completed: boolean;
}

function isTask(value: unknown): value is Task {
  return typeof value === "object" && value !== null &&
    "id" in value && Number.isSafeInteger(value.id) &&
    "title" in value && typeof value.title === "string" &&
    "completed" in value && typeof value.completed === "boolean" &&
    "priority" in value && typeof value.priority === "string" && Object.hasOwn(priorities, value.priority) &&
    "due_date" in value && (value.due_date === null || typeof value.due_date === "string");
}

async function request(method: string, suffix = "", body?: unknown): Promise<unknown> {
  const response = await fetch("/api/tasks" + suffix, {
    method,
    headers: body ? { "Content-Type": "application/json" } : {},
    body: JSON.stringify(body),
  });
  if (response.status === 409 || response.status === 404) {
    throw new Error("The list changed. Reload the page and try again.");
  }
  if (!response.ok) throw new Error("Could not save changes. Please try again.");
  return response.status === 204 ? undefined : response.json();
}

export async function loadTasks(): Promise<Task[]> {
  const data = await request("GET");
  if (!Array.isArray(data) || !data.every(isTask)) throw new Error("Invalid task list");
  return data;
}

export async function saveTask(fields: Partial<Omit<Task, "id">>, id?: number): Promise<Task> {
  const data = id === undefined ? await request("POST", "", fields) :
    await request("PATCH", "/" + id, fields);
  if (!isTask(data)) throw new Error("Invalid task");
  return data;
}

export async function deleteTask(id: number): Promise<void> {
  await request("DELETE", "/" + id);
}

export async function saveOrder(tasks: Task[]): Promise<void> {
  await request("PUT", "/order", { ids: tasks.map(task => task.id) });
}
