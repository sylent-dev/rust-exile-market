# La première recherche lancée par le raccourci : les tests (22aa2, 20d2)

## Pourquoi

Ctrl+D lance maintenant tout seul la première recherche d'un objet à estimer (un rare, un magique, un normal, un joyau, une gemme), dans les limites du site d'échange ; le réglage **Search the offers on the hotkey** (« Chercher les offres au raccourci ») le coupe. Les tests vérifient qu'elle part là où il faut, et surtout qu'elle ne part nulle part ailleurs : pendant une attente, à un Ctrl+C, pour un objet déjà cherché, le réglage décoché. Depuis l'étape 20d2, le réglage **Check the modifiers of a rare item** (« Cocher les modificateurs d'un objet rare ») coche au départ les lignes d'un rare dont le palier est parmi les meilleurs : le test 5 vérifie que la recherche du raccourci part avec elles. Fais les tests d'affilée, sans m'attendre. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche. Puis dis-moi « fait ».

## Avant

1. Ferme Exile Market et Exiled Exchange 2.
2. Dans Konsole (pas dans le terminal de VS Code : son bac à sable Flatpak n'a pas X11, la fenêtre ne s'ouvre pas), dans le dossier du projet, sur la branche à tester :

   ```
   cargo build --release
   ```

   puis lance l'application avec `target/release/exile-market`.

3. Ouvre les réglages (l'engrenage), onglet **Search** (« Recherche ») : sous **Offers** (« Offres »), la première case, **Search the offers on the hotkey**, est cochée. Referme-les.
4. Lance le jeu en **plein écran fenêtré**, dans ton repaire, avec dans l'inventaire quatre objets rares jamais cherchés (A, B, C et D, des armes ou des armures), un unique et un **joyau rare**.
5. Le journal est dans `~/.local/state/exile-market/exile-market.log`. Pour le lire pendant les tests, dans un second onglet de Konsole :

   ```
   tail -f ~/.local/state/exile-market/exile-market.log
   ```

## Les tests

Si une recherche échoue ou est refusée pendant les tests (le réseau, le site d'échange), l'objet suivant dit « The last search failed: click to search. » (« La dernière recherche a échoué : cliquez pour chercher. ») sous « OFFERS », et Ctrl+D ne cherche plus tout seul : c'est voulu. Clique la loupe une fois, attends sa réponse, puis reprends le test.

1. **La recherche part toute seule** : **Ctrl+D** sur A.
   ✅ La fenêtre s'ouvre avec la recherche déjà en cours : « Searching the trade site… » (« Recherche sur le site d'échange… ») et la roue qui tourne à la place de la loupe, sans battement. Le bloc du prix dit « Estimated price » (« Prix estimé ») avec les tirets seuls, sans la ligne « Search the offers below to estimate its price. ». Puis les offres et l'estimation arrivent, sans un clic.
   ✅ Dans le journal, la ligne « Trade site: first search asked by the hotkey », puis « Trade site: N offers found (stat filters: K) ».

2. **Une attente la retient** : moins de 10 secondes après, **Ctrl+D** sur B. Regarde la fenêtre pendant 20 secondes sans rien toucher. Puis refais **Ctrl+D** sur B.
   ✅ B s'affiche avec le décompte dans le bloc (« 8 » au-dessus de « SEC »), la ligne « Search the offers below to estimate its price. » sous les tirets, et rien ne part. À la fin du décompte, la loupe blanche revient et **rien ne part tout seul** : pas de roue, pas de nouvelle ligne « first search asked by the hotkey » dans le journal.
   ✅ Au second Ctrl+D sur B, sa recherche part toute seule, comme au test 1.

3. **Ce qui ne part jamais tout seul** : attends 10 secondes après la recherche du test 2, pour qu'aucune attente ne retienne rien. **Ctrl+D** sur A ; puis sur l'unique ; puis sur le joyau rare. Enfin, dans la fenêtre principale (pas celle par-dessus le jeu), copie C avec **Ctrl+C**.
   ✅ A revient avec ses offres et leur âge (« searched just now », puis « searched 1m ago » passé une minute), sans nouvelle recherche.
   ✅ L'unique montre son prix tout de suite ; sa loupe blanche attend un clic, sans battement.
   ✅ Le joyau dit « Check a stat that sets this item apart to estimate it. » (« Cochez une statistique qui distingue cet objet pour l'estimer. ») ; sa loupe attend, sans battement.
   ✅ C, copié avec Ctrl+C, garde la ligne « Search the offers below to estimate its price. » et sa loupe blanche : rien ne part. (L'anneau blanc qui s'élargit deux fois autour de la loupe ne se voit que si la fenêtre principale est à l'écran dans les 2 secondes après la copie, sur un deuxième écran.)
   ✅ Dans le journal, aucune ligne « first search asked by the hotkey » depuis le test 2.

4. **Le réglage décoché** : dans les réglages, décoche **Search the offers on the hotkey**, puis **Ctrl+D** sur C. Clique ensuite sur la loupe. Recoche le réglage à la fin.
   ✅ C s'affiche comme avant l'étape 22aa : la ligne « One search per click, within the limits of the trade site. », la loupe qui bat deux fois, et rien ne part avant ton clic. Au clic, les offres arrivent.

5. **Les lignes d'un rare cochées par leur palier** : dans les réglages, onglet **Search** (« Recherche »), sous **Filters** (« Filtres »), à la ligne **Check the modifiers of a rare item** (« Cocher les modificateurs d'un objet rare »), clique la pastille **T1 → T3**. Attends 10 secondes après la recherche du test 4, puis **Ctrl+D** sur D, et note le K de sa ligne « Trade site: N offers found (stat filters: K) » dans le journal : le nombre de filtres de statistiques partis avec la recherche, un par ligne de modificateur cochée et par total coché du groupe **Pseudo** (un DPS ou une défense cochés n'en sont pas). Ensuite, D encore affiché, rouvre les réglages et clique la pastille **None** (« Aucun »). Attends 10 secondes après la recherche de D, puis clique la flèche de rafraîchissement qui a remplacé la loupe (au survol : « Search again », « Chercher à nouveau »). Si le réglage ne coche aucune ligne de D (aucun palier T1, T2 ou T3 écrit sous ses lignes, toutes déjà comptées par un total, un DPS ou une défense cochés, ou un modificateur non révélé sur D), refais le test avec un autre rare jamais cherché.
   ✅ Dans les réglages, la pastille **T1 → T3** devient blanche, sa flèche sombre, et la ligne sous les pastilles dit « The modifiers of tiers 1 to 3 of a rare item start checked. » (« Les modificateurs de paliers 1 à 3 d'un objet rare partent cochés. »), sur une seule ligne.
   ✅ La recherche de D part toute seule, comme au test 1. Sous **Prefixes** et **Suffixes** (« Préfixes », « Suffixes »), chaque ligne dont le palier écrit dessous est T1, T2 ou T3 est cochée (les lignes d'un modificateur hybride suivent le palier écrit sous sa dernière ligne), sauf celles que compte déjà un total coché du groupe **Pseudo** (résistances, vie, mana, attributs), un DPS coché du groupe **Weapon** (« Arme » : dégâts et vitesse d'attaque) ou une défense cochée du groupe **Defences** (« Défenses » : ce qui ajoute à l'armure, à l'évasion ou au bouclier d'énergie de l'objet, ou les augmente). Une ligne T1 reste aussi décochée quand aucune table de modificateurs ne connaît son modificateur (c'est peu fréquent) : le journal écrit alors, quand l'objet s'affiche, une fois par session pour ce modificateur sur cette base, une ligne « Game data, no table for the modifier … ». Si une ligne T1 reste décochée sans cette ligne dans le journal, note-le en remarque avec la base de D : les données du jeu peuvent ne pas connaître cette base, ou une ligne du modificateur, sans rien écrire. Les lignes de palier 4 et au-delà, celles sans numéro de palier, les implicites, les runes et les enchantements restent décochés.
   ✅ La seconde fois, les réglages se rouvrent sur l'onglet **Search**, celui que tu as quitté. Sur **None**, la ligne sous les pastilles dit « Every modifier of a rare item starts unchecked. » (« Tous les modificateurs d'un objet rare partent décochés. »), et les lignes de D que le réglage avait cochées se décochent aussitôt, sans nouvelle recherche : ses offres restent affichées.
   ✅ Au clic, la recherche repart, et dans le journal sa ligne « Trade site: N offers found (stat filters: K) » donne un K plus petit que celui de la première recherche de D : les lignes cochées par le réglage étaient bien dans la première recherche, et n'y sont plus. Deux K égaux alors que le réglage avait coché des lignes de D : ❌, avec ces deux lignes du journal en remarque.

6. **Test libre** : trie ton butin au raccourci pendant quelques minutes, comme en jeu, le réglage coché.
   ✅ Jamais plus d'une recherche toutes les 10 secondes ; note toute recherche que tu n'attendais pas, et toute attente longue (« Trade site limit reached: next search in … »).

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. La recherche part toute seule | | |
| 2. Une attente la retient | | |
| 3. Ce qui ne part jamais tout seul | | |
| 4. Le réglage décoché | | |
| 5. Les lignes d'un rare cochées par leur palier | | |
| 6. Test libre | | |
