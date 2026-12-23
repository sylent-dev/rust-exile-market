# Game data report

Written by `tools/game-data` with the data, from the commit a025aebee21c7cda8076186806df482bba791204 of Exiled Exchange 2 and the commit 5927aca2050f77da4652dd7378d7c96bc7a39726 of the data of RePoE. Not read by the application: what the generator left out or found odd, to compare with the report of the previous patch (`git diff`).

## Bases without tags

- `en: Timeless Jewel`
- `fr: Joyau intemporel`

## Modifier lines known without the + of their number

- `+#% Monster Elemental Resistances as #% Monster Elemental Resistances`
- `Expeditions have +#% Surpassing chance to Duplicate Runic Monsters in Map as Expeditions have #% Surpassing chance to Duplicate Runic Monsters in Map`
- `Expeditions have +#% Surpassing chance to contain an additional Verisium Remnant as Expeditions have #% Surpassing chance to contain an additional Verisium Remnant`
- `Verisium Remnants have +#% chance to add an additional Runic Modifier in Map as Verisium Remnants have #% chance to add an additional Runic Modifier in Map`

## Modifier lines without template, their modifier left out

- `#% increased Fishing Line Strength`
- `#% increased Fishing Pool Consumption`
- `#% increased Fishing Range`
- `#% increased Quantity of Fish Caught`
- `#% increased Rarity of Fish Caught`
- `Karui Stone Hook`
- `Rhoa Feather Lure`
- `block_%_damage_taken_while_active_blocking`
- `minion_area_of_effect_+%`

## Modifiers of a currency that ESSENCES and ALLOYS don't list, left out

- `AlloyLocalWardIncreasePercent2`
- `AlloyManaNearbyAllyAttackSpeedHybrid1`
- `AlloySpiritPresenceAreaOfEffectHybrid1`
- `EssenceGrantedPassive`

## Prefixes and suffixes of a domain the application doesn't read, left out

- `assassin_coin: 353`
- `atlas: 143`
- `conquerors: 70`
- `crafted: 9`
- `expedition_relic: 62`
- `heist_area: 294`
- `heist_npc: 404`
- `heist_trinket: 123`
- `leaguestone: 2`
- `memory_line: 19`
- `monster: 227`
- `reforged: 14`
- `sanctum_relic: 138`
- `sentinel: 33`
- `strongbox: 179`
- `ultimatum_key: 31`
- `veiled: 2`

## Prefixes and suffixes that roll on no released base, left out

- `desecrated: 39`
- `item: 203`

## Prefixes and suffixes that roll on no tag, left out

- `area: 8`
- `desecrated: 19`
- `flask: 11`
- `item: 1025`
- `misc: 84`
- `tablet: 4`

## Stats in English only

- `#% chance to inflict Bleeding on Hit`
- `Grants # Rage on Hit`
- `Immune to Chill`

## Stats in French only

- `#% increased Rarity of Items found`

## Stats with other trade ids in French

- `#% chance to inflict Bleeding`
- `#% increased Rarity of Items found in Map`
- `Cannot be Chilled`
- `Gain # Rage on Hit`
- `Has # Charm Slot`
