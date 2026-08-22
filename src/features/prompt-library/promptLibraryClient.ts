import { invoke } from "@tauri-apps/api/core";

export type MyPromptInput = {
  title: string;
  content: string;
  description: string;
  category: string;
  tags: string[];
  language: string;
  platforms: string[];
  notes: string;
};

export type MyPrompt = MyPromptInput & {
  id: string;
  favorite?: boolean;
  useCount?: number;
  lastUsedAt?: number | null;
};

export type BuiltInPrompt = MyPromptInput & {
  id: string;
  originId: string;
};

export type ExportedPrompt = MyPrompt & {
  createdAt: number;
  updatedAt: number;
};

export type PromptLibraryExport = {
  version: number;
  prompts: ExportedPrompt[];
};

export function listMyPrompts(): Promise<MyPrompt[]> {
  return invoke("list_my_prompts");
}

export function exportPromptLibrary(): Promise<PromptLibraryExport> {
  return invoke("export_prompt_library");
}

export function importPromptLibrary(
  promptLibrary: PromptLibraryExport
): Promise<MyPrompt[]> {
  return invoke("import_prompt_library", { promptLibrary });
}

export function listBuiltInPrompts(): Promise<BuiltInPrompt[]> {
  return invoke("list_built_in_prompts");
}

export function searchPromptLibrary(query: string): Promise<MyPrompt[]> {
  return invoke("search_prompt_library", { query });
}

export function copyPromptToClipboard(content: string): Promise<void> {
  return invoke("copy_prompt_to_clipboard", { content });
}

export function recordPromptUse(id: string): Promise<MyPrompt | null> {
  return invoke("record_prompt_use", { id });
}

export function createMyPrompt(input: MyPromptInput): Promise<MyPrompt> {
  return invoke("create_my_prompt", { input });
}

export function updateMyPrompt(
  id: string,
  input: MyPromptInput
): Promise<MyPrompt> {
  return invoke("update_my_prompt", { id, input });
}

export function duplicateBuiltInPrompt(id: string): Promise<MyPrompt | null> {
  return invoke("duplicate_built_in_prompt", { id });
}
