// Cụm tìm đồ ở vendor, viết tay. Đã đối chiếu với chữ của mọi mod trang bị trong dữ liệu RePoE.
import type { Game } from "./types";

export interface RegexPreset {
  text: string;
  find: string;
  /** Khớp thêm vài mod gần giống. */
  loose?: boolean;
}

const COMMON: RegexPreset[] = [
  { text: "Movement Speed", find: "sed mov" },
  { text: "Maximum Life", find: "m life" },
  { text: "Maximum Mana", find: "m mana" },
  { text: "Maximum Energy Shield", find: "m energy sh" },
  { text: "Fire Resistance", find: "fire res" },
  { text: "Cold Resistance", find: "cold res" },
  { text: "Lightning Resistance", find: "ning res" },
  { text: "Chaos Resistance", find: "chaos res" },
  { text: "All Elemental Resistances", find: "all ele" },
  { text: "+Level of all … Skills", find: "el of all" },
  { text: "Increased Physical Damage", find: "d phys" },
  { text: "Attack Speed", find: "attack sp" },
  { text: "Cast Speed", find: "cast sp" },
  { text: "Rarity of Items", find: "y of items" },
  { text: "Strength", find: "o str" },
  { text: "Dexterity", find: "o dex" },
  { text: "Intelligence", find: "o int" },
];

export const VENDOR: Record<Game, RegexPreset[]> = {
  poe2: [...COMMON, { text: "Spirit", find: "o spirit" }],
  poe1: [
    ...COMMON,
    { text: "3-link", find: "(-\\w){2}" },
    { text: "4-link", find: "(-\\w){3}" },
    { text: "5-link", find: "(-\\w){4}" },
    { text: "6-link", find: "(-\\w){5}" },
  ],
};
