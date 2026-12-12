# Changelog

All notable changes to Lotus. Versions follow [Semantic Versioning](https://semver.org); while
it's 0.x, anything may still change.

## [Unreleased]

## [1.4.1] — 2026-12-12

### Fixed
- Foundry: relic drop sources show how many you own across all refinements. Relics with zero
  copies are greyed out.
- Foundry: a failed load shows a notice with Retry instead of staying on "Loading…" (or quietly
  keeping old data).
- Inventory and Mastery Helper: market prices that failed to load are asked again (on scroll or
  sort in Inventory, and for parts added by a new capture in Mastery Helper's With platinum)
  instead of staying blank until a restart.
- Overlay: links to similar riven auctions on warframe.market open; only item pages were allowed.
- Popups (riven, Welcome, What's New, the full-screen currency chart, Mastery Helper's crafting
  tree and relic detail) keep the keyboard inside them, like the item popup already did, and
  move focus into the popup when it opens.

## [1.4.0] — 2026-12-12

### Added
- Overlay: riven panels can be moved. Press Ctrl+Tab, then drag a panel by its title bar. The
  chat-link panel and the reroll Current and New roll panels each keep their own spot (saved as a
  share of the window, so it holds at any resolution); double-click the title bar to reset.
- Rivens: a hand-picked ideal positives list on Burston and Ambassador (Crit damage and Crit chance
  best, Multishot; spliced Viral and Weak point damage best, Corrosive). Burston shows it as one
  column with the best first; Ambassador as Stats and Spliced stats side by side in one card.

### Changed
- Rivens: Zoom is the best negative on every weapon whose riven can roll it (guns, not melee). It
  heads Ideal negatives, is added where the grading sheet leaves it out, and a Zoom negative counts
  as harmless in the grade.
- Rivens: riven stat values from DE's own Public Export now replace Public Export Plus's, which
  lags. Impact, Puncture and Slash are 0.02 on every riven type (were 0.0133; archgun 0.01).
  Cached riven data built by older versions is rebuilt at startup.
- Overlay: the overlay window is left out of screen captures, so a panel moved over a riven card
  doesn't spoil the card read. OBS, Discord streaming and screenshot tools don't show it either.

### Fixed
- Rivens and inventory: after a trade, captures could keep saving an older copy of the inventory
  still in the game's memory (the scanner kept the largest copy, and trading a riven away makes the
  inventory smaller), so traded rivens stayed listed and new ones never appeared. The copy with the
  newest `LastInventorySync` now wins, and a capture older than the stored one is skipped.
- Chat: riven suggestions update after every capture instead of only when the page opens.

## [1.3.2] — 2026-12-06

### Fixed
- Rivens: Parry Angle is read and graded. Cards show it as "+90.2 Parry Angle" with no "%", but
  it is a percentage (wiki: Riven Mods), so the reader took it as 90.2 instead of 0.902, no rank
  fit, and the stat was left as "not read". Owned rivens showed it as "+0.9" for the same reason.

## [1.3.1] — 2026-12-01

### Changed
- Mastery Helper: the "From relics" tab is now "Relics" and "With platinum" is now "Trading".
- Inventory: tabs are text with an underline on the current one instead of a filled blue button.
- Inventory: Ready / Short / MR lock are small chips like Mastery Helper's "Foundry" and
  "Inventory" chips, on cards and in the item popup.
- Inventory: when the header folds the filters away, a "Filtered:" line shows what's on, each
  removable, with Clear. Empty results name the filters causing them ("No parts match Prime +
  Warframe") with a Clear filters link.
- Inventory: larger text on Parts, Mods and Arcanes cards; on Parts cards the picture is centred
  between the card's top and the item name.
- Mastery Helper: the Intrinsics list sits under its ring like the other boxes.

### Fixed
- Inventory: relic and Prime Set rows open from the keyboard (their name is a button that says
  whether it's expanded); filter chips announce which is selected; tabs move with the arrow keys;
  search and dropdowns show a focus ring.
- Popups keep keyboard focus inside them (Tab wraps) instead of reaching the page behind.
- Rivens: the search, Grade and Sort controls stay on the right, on the same row as the tabs,
  instead of wrapping onto their own line at the left on narrower windows.

## [1.3.0] — 2026-11-30

### Changed
- Mastery Helper: starred items come first in Easy, From relics and With platinum, each
  group still in the tab's usual order.
- Inventory: opening a part or blueprint shows a popup like the Foundry's instead of a side panel.
- Inventory: a blueprint's build status is plain text after its kind ("Blueprint · Ready"),
  without icons; cards no longer say "Unknown".
- Inventory: a prime part's popup lists the relics it drops from, with its rarity in each and
  how many of that relic you own (0 when none).
- Build Plans is now a side panel on the Inventory page (toggle in the toolbar) instead of its
  own page. Search finds every craftable item, owned or not; the panel lists the planned items
  and the resources they need combined.
- Build Plans: recipes come from the same lookup as the Inventory popup's ingredients, so
  blueprints like Adra Mutagen and weapon part blueprints (Aeolak Receiver) show their
  ingredients, and part blueprints can be found in search.
- Inventory: a "+" on each Parts card adds it to Build Plans. A part adds its item's main
  blueprint; a blueprint from a set asks whether to add the whole set.
- Inventory: the tabs, search and sort stick to the top while scrolling; the filter row folds
  away and the header shrinks, like Mastery Helper's. Cards are larger (5 per row at most).
- Item popups (Foundry and Inventory) are drawn 15% larger.
- Foundry: recipe circles grow to fill the space beside the item picture.
- Inventory → Mods prices: the rarity colour tints the card border instead of a thick left stripe.

### Added
- Foundry: a recipe's resources list the recommended places to farm them (3–4 missions,
  best first) instead of raw drop sources, for 33 mission-farmed resources; Kuva lists
  Arbitrations, weekly vendors, Kuva Siphon/Flood, Taveuni and Tamu.

### Removed
- Mastery Helper: Prime Targets page.

## [1.2.1] — 2026-11-30

### Added
- Tools: a switch to hide the "This week in the Circuit" card on Home (the "Home checklists"
  section is now "Home cards"). Hidden, it keeps your picks.

## [1.2.0] — 2026-11-30

### Added
- Daily checklist: see remaining Focus and Syndicate Standing from your last inventory capture.
- Mastery Helper: track a Prime part, rank your relics by their drop chance,
  and see compatible live Void Fissures.
- Inventory: save blueprints in Build Plans and see one shopping list for their combined costs.
- Home: see the current Circuit rewards alongside your collection and plan your weekly picks.
- Inventory: see which owned blueprints are buildable. Open a blueprint to see the ingredients
  for one craft, including what you own and what's missing.

### Changed
- Riven reroll: the new roll is read 4 s after a cycle (was 4.5 s). A misread is still read once
  more, behind the scenes, 1 s later.
- Overlay windows get only the permissions they use, and the desktop app has a content security
  policy.

### Fixed
- Capture: an inventory is stored in full or not at all, and is filed under the account that's
  logged in; a capture that can't be stored is reported as failed.
- Inventory: when data can't load, views show a retry and keep the last data instead of going
  blank.
- Market prices: a price that fails is retried later on its own, without holding up the queue.
- Blueprint recipes are worked out from the full item catalog and respect mastery rank locks.

## [1.1.2] — 2026-11-28

### Fixed
- Riven overlay: a riven was taken for one of yours when only its name matched. A riven's name
  comes from its positive stats only, so two rivens can share it with different curses (AX-52
  Cori-acricron with -Multishot and with -Puncture): the overlay showed your riven's stats and
  "yours" for a different card. An owned riven now counts only when every number on the card
  matches it; otherwise the card is worked out from its own numbers.
- Riven reroll: the new roll is read 4.5 s after a cycle (was 3.5 s), as effects over the card
  could spoil the first read. A new roll or kept riven still misread after its retries is read
  once more, behind the scenes, 1 s later, and replaced only if that read is better.
- Riven reroll: a kept new roll keeps the "yours" tag and the riven's rank (the inventory still
  has the old stats until the next capture).
- Riven reroll: when you own two rivens with the cycled riven's name, the overlay no longer
  guesses which one is on screen.

## [1.1.1] — 2026-11-28

### Fixed
- Capture: accounts whose inventory doesn't open with `SubscribedToEmails` were never found
  ("0 possible copies" at every login and mission end). Reported for an account made through
  Steam, which likely has no `SubscribedToEmails` field at all. The scanner now also looks for
  the `"XPInfo":` key every inventory has and steps back to the document's opening brace. The
  capture error now also says how many `XPInfo` keys were seen.

## [1.1.0] — 2026-11-27

### Added
- Mastery Helper: Market and Dojo tabs. Market lists items whose blueprint the Market sells for
  credits, plus the Mk1 weapons (sold built). Dojo lists items researched in a Clan Dojo lab, with
  the lab. Both have the Favorites and Hide mastered filters, a category filter (Warframes,
  Primary, Secondary, Melee, Archwing, Companions), and a card opens the item's recipe. Dojo
  can also be narrowed to one research lab.

## [1.0.3] — 2026-11-24

### Fixed
- Chat: "[" no longer suggests blueprints, which have no link in the game; the item or part
  itself is suggested ("Saryn Prime Chassis", not "Saryn Prime Chassis Blueprint").
- Chat: "[" no longer suggests glyphs, sigils, Honoria or skins (with helmets, syandanas, armor
  and ephemeras), except ones sold on warframe.market.

## [1.0.2] — 2026-11-23

### Fixed
- Chat: typing "[" now suggests every item in the game, not only ones sold on warframe.market.
  Untradable items (Excalibur Umbra, resources, Gear, cosmetics, quest items, non-Prime
  frames and weapons…) come from WFCD's item data; relics are suggested once each as
  "Axi A1 Relic". The list also refreshes when the item data finishes loading after the page
  is already open.
- Chat: a "]" typed right after picking an item suggestion is skipped, so the link doesn't end
  in two brackets ("[Saryn Prime]]").
- Chat: picking a suggestion while the cursor is inside an existing link replaces that whole
  link. The old name's leftover text, its "]" (or "]]") and a " set" after it are cleared, so
  "[Ash|Saryn Prime] set" becomes "[Ash Prime] set", not "[Ash Prime] setSaryn Prime] set".

## [1.0.1] — 2026-11-21

### Fixed
- Closing Lotus now quits it. Before, the hidden game overlay window kept the app running in
  the background (still listening to the game log and refreshing prices) until it was ended
  in Task Manager.
- Riven overlay: a faction multiplier read as "xO.61" (letter O) no longer drops the negative
  stat, which made the other numbers fit no rank.
- Riven overlay: a stat whose number hid behind its icon right after a bracketed label
  ("Critical Chance (x2 for Heavy Attacks)" then "Range") is no longer glued onto that label.
- Riven overlay: a misread riven name ("Hexa-critat10", "Forti-loctldo") is shown as the real
  name its stats spell.
- Riven overlay: rivens for weapons too new for Lotus's data (Nunchasa) are worked out from the
  game log's weapon.

## [1.0.0] — 2026-10-27

### Added
- Chat page: save lines to paste into the game's Trade and Recruit chats, each with a Copy
  button and an optional title, plus a Notes box. Typing "[" suggests tradable item names (the
  game turns them into item links), an emoji picker adds the game's chat emojis, and Trade lines
  show a character count that warns past the chat's 180-character limit. Kept in this app only.

### Fixed
- Part blueprints WFCD doesn't list (Riot-848's Barrel and others) showed names made from their
  path ("1999 Ent Hybrid Pistol Barrel Blueprint"); they're now named after the part they build
  and sorted under its weapon.
- The New Strange quest items (Scorched Beacon, Chroma Signal, Chroma Mark) and their blueprints
  showed as "Chroma Beacon CComponent" and similar.

## [0.1.13] — 2026-10-25

### Fixed
- Riven Ammo Efficiency had its sign backwards (DE's data stores it negative): a "+55.5% Ammo
  Efficiency" positive showed as "-55.5%" on owned rivens, and the overlay read it off cards as
  a negative. A gain is now the positive and a loss the negative, as in game.

## [0.1.12] — 2026-10-25

### Changed
- Riven ideal positives no longer list Blast or weak point crit chance and damage as Best
  (Corrosive and Viral stay). All three still count as wanted stats when grading.

### Fixed
- Foundry's Incarnon filter (was "Incarnon genesis") only found weapons you'd already unlocked
  Incarnon on. It now lists every weapon with an Incarnon form: each of the 45 Genesis weapons
  with all its variants (Mk1-Braton, Braton Prime, Braton Vandal…; 90 weapons) plus the
  Incarnon weapons of their own (Felarx, Thalys…). Cards still tag the ones you've unlocked.

## [0.1.11] — 2026-10-25

### Changed
- Right-clicking in Lotus no longer opens the browser menu (Back, Reload, Inspect…); text fields
  keep theirs for cut, copy and paste.
- The Trade Chat tab (still to come) is now just Chat.
- Riven grades count the spliced combined elements (Blast, Corrosive, Gas, Magnetic, Radiation,
  Viral) and weak point crit chance and damage as wanted on every weapon; the grading sheet
  predates them. The new damage to Orokin, Scaldra and Techrot never count. Ideal positives list
  Blast, Corrosive, Viral and (guns only) the weak point stats as Best.
- Rivens with spliced traits (combined elements, Status Damage, weak point, new factions) are
  graded instead of showing "Collecting data": their ranges come from DE's data now. Only a
  trait whose numbers aren't known (one a card read couldn't identify) still waits for data.
- Riven ideal stats read the grading sheet's new codes: CORRO (Corrosive, which showed as
  "Corro" beside Corrosive), SDMG (Status damage), WEAKDMG (Weak point damage) and SLAMDAM (Slam
  damage) now show by name and count when grading; DTO/DTS/DTT (new factions) are left out.

## [0.1.10] — 2026-10-25

### Added
- Mastery Helper → Crafting trees: a card for every item built from other weapons (Akjagara,
  Hystrix, Twin Vipers, Lesion…) with its XP, level, parts and how much of its tree you've
  mastered (mastered ones carry the mastered wreath); unmastered ones first, with Favorites and
  Hide mastered filters (remembered). Click a card for its crafting tree: a build diagram of item
  tiles where an item's ingredients meet in one bracket before it (×2 for dual weapons). Each
  tile shows the mastered wreath after the name, or its rank with a rank bar, or Not owned.
  Hover a weapon to keep its chain lit; click it for its recipe and where to get it.

## [0.1.9] — 2026-10-25

### Added
- Foundry: click a card for its full recipe and where to get each part. Lists the main
  blueprint, parts and resources with how many you hold, and what each part's own blueprint
  takes to build. Every part shows where it comes from: star chart node and mission type
  (rotations merged), relic (Intact chance), bounty, enemy, vendor (with its location and price),
  Clan Dojo lab, or the Market. Kuva, Tenet and Coda weapons point to their Lich, Sister or Coda.
  Places link to their wiki page. Vendors, labs and part recipes come from the Warframe wiki's
  data modules, cached and refreshed every 2 weeks; drops come from WFCD.

### Changed
- Inventory → Prime Sets lists only sets you own at least one complete set of; sets you hold
  just some parts of are gone, along with the Full/Partial filter.
- Inventory filters: "Available" is now "Unvaulted".
- The Foundry opens at once: it shows the last list it loaded (kept across visits and restarts)
  while the fresh one loads, builds the first screenful of cards right away and the rest a batch
  per frame, and doesn't draw cards off screen until you scroll near them.
- Foundry cards lift on hover, like the Mastery Helper's and Rivens cards.
- Foundry filters: Ready to build, Enough mastery, Prime resurgence and Contains archon shards
  are gone.
- The Warframe Market tab (still to come) is now Trade Chat, with its own icon.
- Ducanator filters, clearer: "Show" chips are lit for the part types and rarities listed (click
  to leave one out) instead of lighting up to hide them. "May still need" is now "Keep for
  building": checkboxes for unmastered items' parts and nearly finished sets (pick Full, 75%,
  50% or 25%), with "…but still list spare copies" under them. It's greyed out when no keep rule
  is on. The line below reads "Showing N of M". Saved filter choices carry over.

### Fixed
- Dual weapons (Akbronco, Twin Vipers, Dual Kamas and 13 more) listed their single weapon as two
  parts, each "owned" by the same copy, so one Bronco looked like a full Akbronco set. It's now
  one part needed twice.
- MOAs, Hounds, Predasites and Vulpaphylas showed as mastered after one trip to rank 30. They
  give mastery only once gilded (level to 30, gild back to 0, level to 30 again), so an ungilded
  copy's XP no longer counts. Mastery Helper → Easy notes how many more times each must be maxed
  ("Max it 2×: gild after the first", or "Gild it, then max it 1× more").

## [0.1.8] — 2026-10-25

### Added
- Inventory → Prime Sets: every prime set you hold a part of, shown by its main blueprint, with
  how many complete sets you have and the set's warframe.market price (WTS/WTB). Click a set for
  each part: how many you hold and its price. Only tradable copies count (blueprints and prime
  parts, not built warframe parts or weapons); resources like Orokin Cells aren't set parts.
  Filters for full sets and vaulted. Click the Sets owned or Set price column to sort: highest
  first, then lowest first, then back to name order.

### Fixed
- Relic reward overlay: showed nothing, because WFCD's item data (2026-10-23) lists every relic
  with no rewards. Relics without rewards now get them from WFCD's drop data
  (drops.warframestat.us), or from a snapshot that ships with the app
  (`scripts/gen_relic_rewards.py`). This also fixes relic rewards in Inventory → Relics.
- Item data: a downloaded file that's broken (doesn't parse, is empty, or has relics without
  rewards) no longer replaces the cached copy.
- Overlays showed twice: only one Lotus runs at a time now. Opening it again brings the running
  window forward. A second copy drew its own overlays and, without the live game log, read
  riven cards seconds late, so it sometimes showed the old roll as the new one.
- Riven overlays: a spliced Gas line read as "ecas" or "eas" (its icon or a letter misread) is
  now recognised, and when the screen's several reads disagree on a label, one that names a
  stat beats junk. A Kuva Sobek riven with Gas failed with "stat not recognised".
- Riven reroll overlay: a new roll caught mid-fade with a cut-off name ("Boar crt") is read again
  instead of being shown.

- Rivens: melee rivens could get a second "Damage to Grineer" (and other factions) under the
  wrong tag, depending on load order.

### Changed
- Foundry: item art and part circles scale with the window and are the same size on every
  card. Before, circles shrank to fit their set, so a 5-part card had smaller ones than a
  3-part card, and all of them jumped when the column count changed.
- Riven data: stats now also come from DE's own Public Export, which is ahead of Public Export
  Plus. Shotgun rivens roll Zoom again, and the spliced traits (Gas, Viral, Corrosive, Radiation,
  Blast, Magnetic, Status Damage, Weak Point Damage and Critical Chance, Ammo Efficiency,
  Magazine Reloaded when Holstered, Heavy Attack Damage and Wind Up, Parry Angle, Slam Damage,
  Damage to Orokin/Techrot/Scaldra) have their real ranges: they're graded like any stat
  instead of "collecting data". The grading sheet still doesn't cover spliced traits. The app
  checks DE's export at the first start with this version.
- Riven names: where a spliced trait shares an older stat's name part ("laci"/"nus"), the name
  counts it once, as the older stat.
- Riven reroll overlay: after choosing between the old and new roll, the kept riven is read
  again and shown as the current one every time.

## [0.1.7] — 2026-10-23

### Fixed
- Build: the image cache tests each use their own folder, so one test's cleanup can no longer
  delete another's files mid-run (`downloads_once_then_serves_from_disk` failed on CI).

## [0.1.6] — 2026-10-23

### Changed
- Rivens: every riven now uses disposition 1.2 (4/5 dots), matching the game, where DE set all
  weapons to the same disposition. This applies to the Rivens page, the popup and the riven
  overlays. Sort by disposition is gone from the Rivens page, since every riven ties.

### Removed
- Riven overlay: no longer tries a disposition 0.05–0.1 away when a riven's numbers don't fit
  the data's value. With every weapon at 1.2, that could only accept a misread.

## [0.1.5] — 2026-10-21

### Added
- Mastery Helper, Easy: hovering a card shows on the rank bar how much XP the item adds, and the
  percentage it takes you to (or "rank up").
- Mastery Helper, With platinum: click a card for the set's price and each part's price. What to
  buy is highlighted: the missing parts, or the whole set when you own none of its parts.
- Mastery Helper, From relics: click a card for the missing parts, the owned relics that drop
  them (with Intact chances) and their prices.
- Mastery Helper: hovering a row in Game content, Star chart or Intrinsics grows its slice of the
  ring.
- Foundry: a Wiki link on every card.

### Changed
- Mastery Helper: the rank header stays at the top of the page and shrinks as you scroll down.
- Mastery Helper, Easy: also lists sets ready to build and full sets (every part held, some still
  blueprints), after the items you own or are building. Chips read Inventory, Foundry, Ready to
  build and Full set.
- Foundry: a set's part circles stay on one row and shrink to fit.
- Foundry: a warframe part counts as owned whether it's built or still a blueprint (a Chassis
  Blueprint counts toward the Chassis). The tooltip says how many are blueprints, and "Ready to
  build" still needs the parts built.

## [0.1.4] — 2026-10-14

### Added
- A short "what's fixed" popup, shown once after Lotus updates (also under Tools → What's new).
- Tools: **Bring Warframe to front for overlays** (on by default). When a reward screen, reroll or
  chat riven opens while another window is in front, Warframe is brought forward so its cards can
  be read.

### Changed
- Riven overlay: stats are always shown at max rank (rank 8), like the Rivens page, so an
  unranked riven's numbers show what it gives fully upgraded. The panel still says the riven's
  own rank.
- Overlays: the game's log lines are now read as the game writes them (its debug output), instead
  of from EE.log, which the game writes in bursts up to 20 s late. If another app (AlecaFrame,
  DebugView) already reads that channel, Lotus falls back to EE.log; the Tools page shows which.
- Relic rewards overlay: the panels open when the game says the reward cards are up and close 15 s
  later (or when the reward screen closes). If you're tabbed out, the cards are read when you come
  back, and the panels show for the rest of the 15 s.
- Relic rewards overlay: no panels in Requiem fissures.
- Riven overlay: the reroll screen, its cycles and confirms and its closing come from the log
  again, and chat rivens are looked for only after the log names one. The constant screen reading
  is gone.
- Overlays: the panels no longer hide when another window takes the front for less than a
  second, and the cards are never read while another window covers the game.
- Riven overlay: cards still fading in read far better. Two of the four cleaned-up copies now
  stretch the card's own brightness range instead of a fixed one; on real screenshots dimmed to
  40%, cards worked out right went from 17 of 70 to 66.
- Riven overlay: a number OCR misread in a common way (a lost decimal point, a lost or extra 1, a
  1 read as a 7) is repaired when exactly one repair makes every number fit; if none or several
  do, that stat shows as "not read" and the rest of the riven still works out.
- Riven overlay: a number split over two lines (".5% Status Chance" and "+1") is joined back.
- Riven overlay: a faction line read without its number ("Damage to Corpus") still counts as a
  stat, shown as "not read", instead of failing the card; a negative whose "-" was lost with its
  icon ("77.7% Impact") is read as the negative; a negative whose label came out as a few letters
  ("Z m") is the one stat with those letters whose numbers fit (Zoom).
- Riven overlay: a weapon name misread by a letter or two ("Maqistar", "Catabo/yst") is matched
  to the weapon when no other weapon is as close.
- Riven overlay: when a weapon's disposition in the data is out of date (Coda Bassocyst: 0.55 on
  the wiki, 0.6 in game), a riven whose numbers all fit a disposition 0.05–0.1 away is worked out
  at that disposition, instead of one of its stats being shown as "not read".

### Fixed
- Riven overlay: a locked negative read as "0-35.6% Zoom" (lock icon as "0") was dropped. And
  when the copies of a card each read its name differently, the first copy's stats were used on
  their own, even when it was the one that missed a stat; now the stats most copies agree on are
  used, and the shown name is a whole one ("Cell-ampicron", not "npicron").
- Riven overlay: a locked trait whose lock icon was read as a "0" right before the plus
  ("0+126.4% Critical Chance") was dropped, its wrapped "Chance" was glued onto the stat above
  ("Electricity Chance"), and both showed ungraded. A plus now always counts as a sign.
- Riven overlay: the panels no longer close when the "Choose a trait to lock" menu opens on the
  reroll screen.
- Riven overlay: rerolling an unranked (or part-ranked) riven failed with "couldn't grade". The
  reroll screen shows every riven at max rank, but its numbers were worked out at the riven's own
  rank.
- Riven overlay: a new roll at the reroll screen could show wrong numbers (Burston Prime: +266.5%
  Damage and -47.4% Zoom for a card showing +258.8% and -36.4%). It was read while still fading
  in, and at the riven's known rank, numbers that didn't fit were stretched to fit instead of
  rejected. Now such a read is rejected, and a new roll whose name doesn't read yet is read again.
- Relic rewards overlay: nothing showed when you were the squad's host (the game logs the reward
  screen differently for the host).

## [0.1.3] — 2026-10-10

### Changed
- Riven overlay: each card is read four times at once (as shown, and three cleaned-up
  black-on-white copies) and every number and label takes the majority answer, so one bad read
  ("+1 91 .1%", "+34") no longer breaks a riven. Takes about as long as one read did.
- Riven overlay: misread stat labels ("Mulitshot", "Critica1 Damage") match the closest stat
  when only one is that close.
- Riven overlay: once a chat riven is worked out, a later misread of the same card (Torid
  Sati-caritox's "+111.7%" read as "+1 1 .70/0") no longer replaces it with an error.
- Riven overlay: whole percentages whose "%" OCR reads as "0/0" ("+109%" read as "+1 090/0")
  are read as 109%, not 1090.
- Riven overlay: riven stats never reach four digits before the decimal point, so a number
  that does is a misread: one that lost its point ("+1374%") is read as 137.4%, and any other
  makes the overlay read the card again instead of grading it.
- Rivens: weapons newer than the game's data export (Corufell Prime, Steflos Prime, Quassus
  Prime, Kuva Ghoulsaw) are taken from the Warframe wiki and join their family, so their rivens
  work out at the right disposition (Corufell Prime 0.5, not Corufell's 1.05).
- Rivens: "Chance to Gain Combo Count" (melee, negative only) is always the negative. A
  "-12.4%" roll was counted as a positive, so cards with it didn't work out, and owned rivens
  showed it as "+12.4%".
- Riven overlay: the reroll screen's current riven shows as soon as the screen opens, like a chat
  riven, instead of after the game's log catches up (often several seconds).
- Riven overlay: only shows for chat links and on the reroll screen, never on the mod screen's
  riven list (its riven cards were taken for a chat riven). A chat link opened from the mod
  screen still gets it.
- Riven overlay: on the reroll screen the new roll shows as soon as it's on screen, and after
  choosing a roll the overlay drops straight back to one panel for the kept riven. Both used to
  wait for the game's log (seconds late); the screen's CYCLE FOR / CONFIRM button now says when
  a cycle or a confirm happened. That includes having too little Kuva for the next cycle ("INSUFFICIENT
  KUVA" instead of "CYCLE FOR"), and unrelated dialogs in the log no longer keep the overlay up.
- Riven overlay: backing out of the reroll screen to the riven list hides the overlay within
  about half a second (it watches the screen's CYCLE/CONFIRM button instead of re-reading the
  card every half second).
- Riven overlay: a stat whose number OCR can't read no longer stops the riven being graded. A
  damaged number ("+1 f Electricity", the icon took the digits and the "%") or a positive the
  card read missed entirely (the riven's name lists every positive) is shown as "not read" with
  the range its number must be in, and the rest of the riven is graded. Chat cards are read
  again first in case a cleaner read comes through.
- Rivens: a stat the riven's type can't roll any more (DE removed it, e.g. Zoom on shotgun
  rivens) no longer stops the riven being read. It's shown with its number, marked "no longer
  rolls" and left ungraded; the rest of the riven is graded as usual.

## [0.1.2] — 2026-10-10

### Fixed
- Pages now open at the top instead of at the previous page's scroll position.
- Riven overlay: reads cards whose Slash label is hidden by its icon, both as a positive stat
  (worked out from the riven's name) and as the negative (tried as each damage type).
- Riven overlay: rivens for weapons whose disposition changed recently (e.g. Haalvu 0.5 → 0.6
  in September 2026) work out again. Dispositions now come from the Warframe wiki, which
  follows DE's changes; the game's data export doesn't.
- Riven overlay: a faction stat read before its number ("Damage to Infested" without "x0.98")
  is no longer shown as a new trait; the card is read again until the number shows.
- Riven overlay: when the game doesn't say which variant a riven is shown with and the base
  weapon's numbers don't fit, the variants are tried (yours first), e.g. Kompressa Prime.
- Riven overlay: low-rank rivens fit even though the card rounds their small numbers.
- Rivens: archgun rivens with Damage to Infested are graded instead of "collecting data"
  (archguns can't roll it any more, so the game data leaves it out, but older rivens keep it).

## [0.1.1] — 2026-10-10

Version bump only, to test the auto-update path from 0.1.0.

## [0.1.0] — 2026-10-10

First public beta.

### Added
- **Inventory capture:** reads your inventory at login and at mission end (EE.log triggers, a
  read-only memory read), and keeps a local history.
- **Home:** wallet, daily and weekly checklists (remove or add tasks, hide either list in
  Tools), arbitrations with tiers, live Void Fissures, and 30-day charts of platinum, Endo,
  credits and relics opened.
- **Foundry:** every masterable item with its parts and owned counts, mastered, owned and
  buildable status, favourites and filters.
- **Inventory:** parts, relics (sortable counts and rewards), mods (with warframe.market prices),
  arcanes and misc.
- **Mastery Helper:** rank progress, a breakdown by category with progress rings, and the fastest
  ways to gain mastery (easy, from relics, with platinum).
- **Rivens:** every owned riven with roll letters, grade, perfectness, the weapon's ideal stats
  and similar listings on warframe.market. Spliced traits show as "collecting data".
- **Ducanator:** prime parts by ducats per platinum (warframe.market's Ducats tool), with filters
  by part type, rarity, unmastered items, set ownership and spare copies.
- **Riven overlay:** grades riven cards from chat links and the reroll screen in game.
- **Relic rewards overlay:** plat, ducats, vaulted status and set progress under each Void
  Fissure reward card.
- **App:** first-run welcome screen, custom title bar, remembered window size, plain-language
  network errors and an offline banner, opt-in debug logging, and signed auto-updates from
  GitHub Releases.

[Unreleased]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.2.1...HEAD
[1.2.1]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.1.2...v1.2.0
[1.1.2]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.1.1...v1.1.2
[1.1.1]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.0.3...v1.1.0
[1.0.3]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.0.2...v1.0.3
[1.0.2]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.13...v1.0.0
[0.1.13]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/t-2ddy/Lotus-Warframe-Companion-App/releases/tag/v0.1.0
