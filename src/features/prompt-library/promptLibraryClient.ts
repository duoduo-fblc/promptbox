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
};

export function listMyPrompts(): Promise<MyPrompt[]> {
  return invoke("list_my_prompts");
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
