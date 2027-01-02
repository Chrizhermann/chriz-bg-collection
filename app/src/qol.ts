import type { FeatureControl, RecipeView } from "./contracts";
import sections from "./qol.json";

export const qolDefaults = new Set(sections.flatMap(section => section.included));
const categories = new Map(sections.flatMap(section =>
  [...section.included, ...section.optional].map(id => [id, section.title] as const)));

/** Keep full alternative lists and any picks made in All mods, including imported ones. */
export function qolView(view: RecipeView): RecipeView {
  const groups = new Map<string, string>();
  for (const c of view.controls) {
    if (c.choiceGroup && (categories.has(c.id) || c.selected)) {
      groups.set(c.choiceGroup, categories.get(c.id) ?? groups.get(c.choiceGroup) ?? c.category);
    }
  }
  const controls: FeatureControl[] = [];
  for (const c of view.controls) {
    const category = categories.get(c.id) ?? (c.choiceGroup ? groups.get(c.choiceGroup) : undefined)
      ?? (c.selected && c.parent ? categories.get(c.parent) : undefined);
    if (!category && !c.selected) continue;
    const control = { ...c, category: category ?? c.category };
    // The catalog describes the full pack, which also offers NPC conversions.
    // In this setup only the individually selected components are installed.
    if (c.id === "mod:chriz-bg-modpack") {
      control.title = "Chriz BG Modpack";
      control.description = "Required for inventory search, Container QoL and selected fixes. NPC changes have separate switches under All mods.";
      control.sourceLabel = control.title;
    }
    controls.push(control);
  }
  const order = [...sections.map(section => section.title), ...view.categories];
  return { controls, categories: order.filter(category => controls.some(c => c.category === category)) };
}
