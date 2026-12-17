# La première recherche lancée par le raccourci : les tests (22aa2)

## Pourquoi

Ctrl+D lance maintenant tout seul la première recherche d'un objet à estimer (un rare, un magique, un normal, un joyau, une gemme), dans les limites du site d'échange ; le réglage **Search the offers on the hotkey** (« Chercher les offres au raccourci ») le coupe. Les tests vérifient qu'elle part là où il faut, et surtout qu'elle ne part nulle part ailleurs : pendant une attente, à un Ctrl+C, pour un objet déjà cherché, le réglage décoché. Fais les tests d'affilée, sans m'attendre. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche. Puis dis-moi « fait ».

## Avant

1. Ferme Exile Market et Exiled Exchange 2.
2. Dans Konsole (pas dans le terminal de VS Code : son bac à sable Flatpak n'a pas X11, la fenêtre ne s'ouvre pas), dans le dossier du projet, sur la branche à tester :

   ```
   cargo build --release
   ```

   puis lance l'application avec `target/release/exile-market`.

3. Ouvre les réglages (l'engrenage) : sous **Search** (« Recherche »), la première case, **Search the offers on the hotkey**, est cochée. Referme-les.
4. Lance le jeu en **plein écran fenêtré**, dans ton repaire, avec dans l'inventaire trois objets rares jamais cherchés (A, B et C, des armes ou des armures), un unique et un **joyau rare**.
5. Le journal est dans `~/.local/state/exile-market/exile-market.log`. Pour le lire pendant les tests, dans un second onglet de Konsole :

   ```
   tail -f ~/.local/state/exile-market/exile-market.log
   ```

## Les tests

Si une recherche échoue ou est refusée pendant les tests (le réseau, le site d'échange), l'objet suivant dit « The last search failed: click to search. » (« La dernière recherche a échoué : cliquez pour chercher. ») sous « OFFERS », et Ctrl+D ne cherche plus tout seul : c'est voulu. Clique la loupe une fois, attends sa réponse, puis reprends le test.

1. **La recherche part toute seule** : **Ctrl+D** sur A.
   ✅ La fenêtre s'ouvre avec la recherche déjà en cours : « Searching the trade site… » (« Recherche sur le site d'échange… ») et la roue qui tourne à la place de la loupe, sans battement. Le bloc du prix dit « Estimated price » (« Prix estimé ») avec les tirets seuls, sans la ligne « Search the offers below to estimate its price. ». Puis les offres et l'estimation arrivent, sans un clic.
   ✅ Dans le journal, la ligne « Trade site: first search asked by the hotkey », puis « Trade site: N offers found ».

2. **Une attente la retient** : moins de 10 secondes après, **Ctrl+D** sur B. Regarde la fenêtre pendant 20 secondes sans rien toucher. Puis refais **Ctrl+D** sur B.
   ✅ B s'affiche avec le décompte dans le bloc (« 8s »), la ligne « Search the offers below to estimate its price. » sous les tirets, et rien ne part. À la fin du décompte, la loupe blanche revient et **rien ne part tout seul** : pas de roue, pas de nouvelle ligne « first search asked by the hotkey » dans le journal.
   ✅ Au second Ctrl+D sur B, sa recherche part toute seule, comme au test 1.

3. **Ce qui ne part jamais tout seul** : attends 10 secondes après la recherche du test 2, pour qu'aucune attente ne retienne rien. **Ctrl+D** sur A ; puis sur l'unique ; puis sur le joyau rare. Enfin, dans la fenêtre principale (pas celle par-dessus le jeu), copie C avec **Ctrl+C**.
   ✅ A revient avec ses offres et leur âge (« searched …s ago »), sans nouvelle recherche.
   ✅ L'unique montre son prix tout de suite ; sa loupe blanche attend un clic, sans battement.
   ✅ Le joyau dit « Check a stat that sets this item apart to estimate it. » (« Cochez une statistique qui distingue cet objet pour l'estimer. ») ; sa loupe attend, sans battement.
   ✅ C, copié avec Ctrl+C, garde la ligne « Search the offers below to estimate its price. » et sa loupe blanche : rien ne part. (L'anneau blanc qui s'élargit deux fois autour de la loupe ne se voit que si la fenêtre principale est à l'écran dans les 2 secondes après la copie, sur un deuxième écran.)
   ✅ Dans le journal, aucune ligne « first search asked by the hotkey » depuis le test 2.

4. **Le réglage décoché** : dans les réglages, décoche **Search the offers on the hotkey**, puis **Ctrl+D** sur C. Clique ensuite sur la loupe. Recoche le réglage à la fin.
   ✅ C s'affiche comme avant l'étape 22aa : la ligne « One search per click, within the limits of the trade site. », la loupe qui bat deux fois, et rien ne part avant ton clic. Au clic, les offres arrivent.

5. **Test libre** : trie ton butin au raccourci pendant quelques minutes, comme en jeu, le réglage coché.
   ✅ Jamais plus d'une recherche toutes les 10 secondes ; note toute recherche que tu n'attendais pas, et toute attente longue (« Trade site limit: next search in … »).

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. La recherche part toute seule | | |
| 2. Une attente la retient | | |
| 3. Ce qui ne part jamais tout seul | | |
| 4. Le réglage décoché | | |
| 5. Test libre | | |
