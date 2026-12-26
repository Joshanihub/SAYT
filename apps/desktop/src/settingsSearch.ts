export const SETTINGS_CATEGORIES = [
  {
    id: "audio",
    label: "Audio & devices",
    description: "Choose and recover the shared audio output for both decks.",
    keywords: [
      "audio",
      "output",
      "device",
      "speaker",
      "engine",
      "sound",
      "system",
      "default",
    ],
  },
  {
    id: "appearance",
    label: "Appearance & motion",
    description: "Choose a color theme, accent and motion preference.",
    keywords: [
      "theme",
      "color",
      "colour",
      "accent",
      "appearance",
      "contrast",
      "motion",
      "animation",
      "accessibility",
    ],
  },
  {
    id: "keyboard",
    label: "Keyboard shortcuts",
    description: "Review and edit the keyboard commands available in SAYT.",
    keywords: ["keyboard", "shortcut", "hotkey", "key", "command"],
  },
] as const;

export type SettingsCategoryId = (typeof SETTINGS_CATEGORIES)[number]["id"];

export function searchSettingsCategories(query: string) {
  const terms = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  if (terms.length === 0) return SETTINGS_CATEGORIES;

  return SETTINGS_CATEGORIES.filter((category) => {
    const searchableText = [
      category.label,
      category.description,
      ...category.keywords,
    ]
      .join(" ")
      .toLowerCase();
    return terms.every((term) => searchableText.includes(term));
  });
}
