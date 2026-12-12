// Short bug-fix notes, shown once in the app after it updates to that version (newest first).
// One line per fix, in plain words. CHANGELOG.md has the details.
//
// Add an entry before each release: `npm run bump -- x.y.z` refuses a version without one.

export type ReleaseNote = { version: string; fixes: string[] };

export const RELEASE_NOTES: ReleaseNote[] = [
  {
    version: "1.4.1",
    fixes: [
      "Foundry: relic drop sources show how many of each relic you own. Relics you have none of are greyed out.",
      "Foundry: if the page fails to load, a Retry button shows instead of an endless \"Loading…\".",
      "Inventory and Mastery Helper: market prices that failed to load are tried again instead of staying blank.",
      "Overlay: links to similar riven auctions on warframe.market now open.",
      "Popups keep the keyboard inside them, so Tab no longer reaches the page behind.",
    ],
  },
  {
    version: "1.4.0",
    fixes: [
      "Rivens: traded, sold and newly bought rivens now update. The app sometimes kept reading an older copy of your inventory.",
      "Rivens: Impact, Puncture and Slash use their new higher values.",
      "Rivens: Zoom is the best negative on every gun, and a Zoom curse no longer lowers the grade.",
      "Rivens: Burston and Ambassador show a new hand-picked ideal stats list, with spliced stats like Viral.",
      "Overlay: press Ctrl+Tab and drag a riven panel by its title to move it. Double-click the title to put it back.",
      "Overlay: card reading works even with a panel over the riven. Screen recorders no longer show the overlay.",
    ],
  },
  {
    version: "1.3.2",
    fixes: ["Rivens: Parry Angle is read and graded instead of showing as \"not read\"."],
  },
  {
    version: "1.3.1",
    fixes: [
      "Inventory: when you scroll and the filters fold away, a line shows which are on, with Clear. Empty results say which filters hid everything.",
      "Inventory: Ready and Short are small tags, cards have larger text, and the tabs are simpler.",
      "Inventory: relic and Prime Set rows, filter chips and tabs work with the keyboard; popups keep the keyboard inside them.",
      "Mastery Helper: the tabs are now Relics and Trading, and the Intrinsics list sits under its ring.",
      "Rivens: search, Grade and Sort stay on the right of the tabs instead of dropping to their own line.",
    ],
  },
  {
    version: "1.3.0",
    fixes: [
      "Inventory: Build Plans is now a side panel. Search any craftable item and see the resources your plans need combined.",
      "Inventory: a + on each Parts card adds it to Build Plans; a blueprint from a set can add the whole set.",
      "Inventory: parts open in a popup like the Foundry's, and prime parts list the relics they drop from.",
      "Inventory: the tabs and search stay at the top while you scroll, and cards are larger.",
      "Foundry: resources list the best missions to farm them, and recipe circles are larger.",
      "Build Plans and blueprint ingredients now find recipes like Adra Mutagen and Aeolak Receiver.",
      "Mastery Helper: starred items come first in Easy, From relics and With platinum. Prime Targets was removed.",
    ],
  },
  {
    version: "1.2.1",
    fixes: [
      "Home: hide the \"This week in the Circuit\" card from Tools → Home cards. Your picks are kept.",
    ],
  },
  {
    version: "1.2.0",
    fixes: [
      "Home: see your remaining daily Focus and Syndicate Standing, and plan your weekly Circuit picks.",
      "Inventory: open a blueprint to see its ingredients and what you're missing, and save Build Plans with one shared shopping list.",
      "Mastery Helper: track Prime parts, see which of your relics drop them, and find live Void Fissures for them.",
      "Inventory and its tabs show a retry button and keep the last data when loading fails, instead of going blank.",
      "Market prices that fail to load are retried later without holding up the rest.",
      "Riven rerolls: the new roll is read half a second sooner.",
    ],
  },
  {
    version: "1.1.2",
    fixes: [
      "Riven overlay: a riven with the same name as one of yours but a different curse is no longer shown with your riven's stats.",
      "Riven rerolls: the new roll is read a second later, and a misread is read once more behind the scenes, so effects over the card spoil fewer reads.",
      "Riven rerolls: the riven you keep stays marked as yours, with its rank.",
    ],
  },
  {
    version: "1.1.1",
    fixes: [
      "Fixed accounts that never loaded (\"No complete inventory found ... 0 possible copies\"), such as accounts made through Steam.",
    ],
  },
  {
    version: "1.1.0",
    fixes: [
      "New Mastery Helper tabs, Market and Dojo: items you can buy as a blueprint for credits (and the Mk1 weapons), and items researched in a Clan Dojo lab.",
      "Both tabs can be filtered by Favorites, Hide mastered and category (Warframes, Primary, Secondary, Melee, Archwing, Companions); Dojo also by research lab.",
    ],
  },
  {
    version: "1.0.3",
    fixes: [
      "Chat: item suggestions no longer list blueprints; the item or part itself is suggested (Saryn Prime Chassis, not Saryn Prime Chassis Blueprint).",
      "Chat: glyphs, sigils, Honoria and skins are no longer suggested, except ones sold on warframe.market.",
    ],
  },
  {
    version: "1.0.2",
    fixes: [
      "Chat: typing \"[\" now suggests every item in the game, not only ones sold on warframe.market.",
      "Chat: picking a suggestion no longer leaves a doubled \"]]\" at the end of the link.",
      "Chat: picking a suggestion inside an existing link replaces that whole link instead of leaving the old name behind.",
    ],
  },
  {
    version: "1.0.1",
    fixes: [
      "Closing Lotus now quits it instead of leaving it running in the background.",
      "The riven overlay reads more cards right: a faction multiplier like \"x0.61\" no longer goes missing, and a stat hidden behind its icon is no longer joined to the line above.",
      "Misread riven names are shown as the real name, and rivens for brand-new weapons like the Nunchasa work.",
    ],
  },
  {
    version: "1.0.0",
    fixes: [
      "New Chat page: save your Trade and Recruit messages and copy them into the game in one click, with item name and emoji suggestions.",
      "Part blueprints like Riot-848's Barrel show their real names instead of names made from game file paths.",
      "The New Strange quest items show as Scorched Beacon, Chroma Signal and Chroma Mark.",
    ],
  },
  {
    version: "0.1.13",
    fixes: [
      "Riven Ammo Efficiency shows the right way round: \"+55.5% Ammo Efficiency\" is a positive, on the Rivens page and in the overlay.",
    ],
  },
  {
    version: "0.1.12",
    fixes: [
      "Foundry's Incarnon filter shows every weapon that can get an Incarnon form, with all its variants, not only ones you've already unlocked.",
      "Riven ideal stats no longer mark Blast or the weak point stats as Best.",
    ],
  },
  {
    version: "0.1.11",
    fixes: [
      "Rivens with spliced stats get a grade again instead of \"Collecting data\".",
      "Combined elements and weak point stats count as good riven stats; damage to the new factions doesn't.",
      "Corrosive no longer shows twice (as \"Corro\") in a riven's ideal stats, and Status damage and Slam damage show by name.",
      "Right-clicking no longer opens the browser menu.",
    ],
  },
  {
    version: "0.1.10",
    fixes: [
      "New Mastery Helper tab, Crafting trees: every item built from other weapons, with what you've mastered along the way.",
      "Click one to see its crafting tree, and click any weapon in it for its recipe and where to get it.",
      "Filter the tab to your favorites or hide what you've already mastered.",
    ],
  },
  {
    version: "0.1.9",
    fixes: [
      "Click a Foundry card to see its full recipe and where to get every part: mission, relic, bounty, enemy, vendor, Dojo lab or Market.",
      "MOAs, Hounds, Predasites and Vulpaphylas only count as mastered once gilded; Mastery Helper shows how many more times to max them.",
      "Dual weapons like Akbronco need two copies of the single weapon again, instead of one copy counting twice.",
      "The Foundry opens instantly, and its cards lift on hover.",
      "Clearer Ducanator filters: choose what to show, and which parts to keep for building.",
      "Prime Sets lists only sets you own in full; the Warframe Market tab is now Trade Chat.",
    ],
  },
  {
    version: "0.1.8",
    fixes: [
      "The relic rewards overlay works again: the item data Lotus uses had lost every relic's rewards.",
      "Overlays no longer show twice: only one Lotus runs at a time, and opening it again brings it forward.",
      "Riven reroll overlay: the riven you keep is read again after every choice, and half-faded cards are read again.",
      "Riven overlays read a Gas line its icon garbled (\"ecas\") correctly.",
      "Riven stats are up to date: shotgun rivens roll Zoom again, and spliced traits like Gas and Status Damage are graded.",
      "Foundry pictures and part circles scale with the window and are the same size on every card.",
      "New Inventory tab, Prime Sets: sets you own, with set and part prices; click Sets owned or Set price to sort.",
    ],
  },
  {
    version: "0.1.7",
    fixes: [
      "No changes in the app itself: this release fixes a test that sometimes failed during the build.",
    ],
  },
  {
    version: "0.1.6",
    fixes: [
      "Rivens now use disposition 1.2 for every weapon, matching the game's change, so their numbers are right again.",
    ],
  },
  {
    version: "0.1.5",
    fixes: [
      "Foundry and the relic overlay now count a part you hold as a blueprint as owned.",
      "Mastery Helper: Easy now also lists sets you can build, and hovering a card shows its XP on the rank bar.",
      "Mastery Helper: click a From relics or With platinum card for part prices, relic drops and the set price.",
      "Mastery Helper: the rank bar stays at the top while you scroll.",
    ],
  },
  {
    version: "0.1.4",
    fixes: [
      "Overlays no longer show up late or flicker: Lotus now gets the game's log lines as they happen.",
      "Relic rewards overlay now works when you're the squad's host.",
      "Relic reward panels stay up for the whole 15 s choice, even if you alt-tab out and back.",
      "Rerolled rivens are no longer read mid-animation (which gave wrong numbers).",
      "Rerolling an unranked riven no longer fails to grade.",
      "The reroll panels stay open while the \"Choose a trait to lock\" menu is up.",
      "Locked traits on riven cards are no longer dropped or mixed into another stat.",
    ],
  },
];
