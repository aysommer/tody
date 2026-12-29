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
  version: number;
  completed: boolean;
}

function isTask(value: unknown): value is Task {
  return typeof value === "object" && value !== null &&
    "version" in value && Number.isSafeInteger(value.version) &&
    "id" in value && Number.isSafeInteger(value.id) &&
    "title" in value && typeof value.title === "string" &&
    "completed" in value && typeof value.completed === "boolean" &&
    "priority" in value && typeof value.priority === "string" && Object.hasOwn(priorities, value.priority) &&
    "due_date" in value && (value.due_date === null || typeof value.due_date === "string");
}

export class AccessDenied extends Error {}

let role: string | null = null;
export function canEdit(): boolean {
  return role === "editor";
}

async function request(method: string, suffix = "", body?: unknown): Promise<unknown> {
  const response = await fetch("/api/tasks" + suffix, {
    method,
    headers: {
      Authorization: "Bearer " + sessionStorage.getItem("tody-key"),
      ...(body ? { "Content-Type": "application/json" } : {}),
    },
    redirect: "error",
    body: JSON.stringify(body),
  });
  if (response.status === 401) {
    sessionStorage.removeItem("tody-key");
    throw new AccessDenied("Invalid or revoked key. Sign in again.");
  }
  if (response.status === 429) throw new Error("Too many requests. Try again in a minute.");
  if (response.status === 403) throw new Error("Editor access is required.");
  if (response.status === 422) throw new Error("Check the fields and the 500-task limit.");
  if (response.status === 409 || response.status === 404) {
    throw new Error("The list changed. Reload the page and try again.");
  }
  if (!response.ok) throw new Error("Could not save changes. Please try again.");
  role = response.headers.get("x-tody-role");
  return response.status === 204 ? undefined : response.json();
}

export async function loadTasks(): Promise<Task[]> {
  const data = await request("GET");
  if (!Array.isArray(data) || !data.every(isTask)) throw new Error("Invalid task list");
  return data;
}

export type Patch = Partial<TaskFields & { completed: boolean }>;

function revision(task: Task): string {
  return "/" + task.id + "?version=" + task.version;
}

export async function saveTask(fields: Patch, task?: Task): Promise<Task> {
  const data = task ? await request("PATCH", revision(task), fields) :
    await request("POST", "", fields);
  if (!isTask(data)) throw new Error("Invalid task");
  return data;
}

export async function deleteTask(task: Task): Promise<void> {
  await request("DELETE", revision(task));
}

export async function saveOrder(previous: Task[], tasks: Task[]): Promise<void> {
  await request("PUT", "/order", {
    previous: previous.map(task => task.id),
    ids: tasks.map(task => task.id),
  });
}
