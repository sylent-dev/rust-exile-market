# Fenêtre par-dessus le jeu fermée quand on quitte le jeu (22ab2) : les tests

## Pourquoi

Avant, la fenêtre par-dessus le jeu ne se fermait que sur un clic hors d'elle, et sous Wayland ce clic n'est pas vu dans la fenêtre d'une application Wayland : après Alt+Tab, ou une fois le jeu fermé, elle restait sur le bureau. Elle se ferme maintenant dès que le jeu est quitté. Les tests vérifient qu'elle se ferme quand il faut, et surtout qu'elle ne se ferme pas toute seule dans le jeu (à part quand le curseur s'éloigne, étape 20c, guide [overlay-moving-away](overlay-moving-away.md)), sur deux écrans puis sur un seul (là, la fenêtre devient elle-même la fenêtre active, ce qui n'a pas encore été mesuré). Fais-les d'affilée ; un ✅ suffit quand ça marche, détaille seulement ce qui cloche.

## Avant

1. Ferme Exile Market et Exiled Exchange 2.
2. Dans Konsole (pas dans le terminal de VS Code : son bac à sable Flatpak n'a pas X11), dans le dossier du projet, sur la branche à tester :

   ```
   cargo run --release
   ```

3. Dans un second onglet de Konsole, suis le journal (`-F` suit le nouveau fichier à chaque lancement d'Exile Market) :

   ```
   tail -F ~/.local/state/exile-market/exile-market.log
   ```

4. Ouvre **Kate** (une application KDE, donc une fenêtre Wayland), avec un document vide.
5. Lance le jeu en **plein écran fenêtré**, dans ton repaire, avec un flacon sur la touche `1`.

## Les tests

Sur ton installation habituelle, à deux écrans :

1. **Alt+Tab** : **Ctrl+D** sur un objet rare, clique sur **« Show N stats »**, coche une case, puis clique dans le champ **min** d'une stat qui a une fourchette et tape `999`, sans appuyer sur Entrée. Fais ensuite **Alt+Tab** vers Kate et tape quelques lettres. Reviens au jeu par **Alt+Tab**, appuie sur `1`, puis fais **Ctrl+D** sur un objet.
   ✅ Tant que tu es dans le jeu, la fenêtre reste ouverte (le clic, la case, le champ). À l'Alt+Tab, elle se ferme aussitôt, sans clic, et les lettres s'écrivent dans Kate. Le journal dit « The game was left: the window over the game closes ». Dans la fenêtre principale, le champ ne montre pas `999`, mais le plus grand nombre que la stat accepte. Revenu dans le jeu, `1` boit le flacon, et le Ctrl+D rouvre la fenêtre.

2. **Alt+Tab juste après Ctrl+D** : la fenêtre fermée, fais **Ctrl+D** sur un autre objet et, aussitôt (moins d'une demi-seconde), **Alt+Tab** vers Kate.
   ✅ Aucune fenêtre ne reste par-dessus Kate, et la fenêtre principale d'Exile Market montre l'objet. Le journal dit « The game was left: the window over the game closes » (l'objet est arrivé avant l'Alt+Tab) ou « The game was left: the item of the price-check hotkey only shows in the main window » (après).

3. **Capture par zone** : **Ctrl+D** sur un objet, puis, sans bouger la souris, lance une capture par zone de Spectacle (**Meta+Maj+Impr. écran**).
   ✅ D'après la règle, la fenêtre se ferme dès que la sélection de Spectacle prend l'écran, puisque Spectacle devient la fenêtre active. Note dans la remarque ce que tu vois : la fenêtre fermée ou restée, et si elle est sur l'image.

4. **Le jeu fermé** : **Ctrl+D** sur un objet, puis, la fenêtre ouverte et sans cliquer, **Alt+F4** : le jeu se ferme.
   ✅ La fenêtre par-dessus le jeu disparaît avec le jeu, sans attendre 5 secondes et sans clic. Le journal dit « The windows of Path of Exile 2 are gone » et « The game was left: the window over the game closes », dans un ordre ou dans l'autre : recopie dans la remarque les lignes du journal à partir de l'Alt+F4, dans leur ordre, avec la ligne « The active window, of class …, isn't the game » s'il y en a une. Leur ordre dit ce qui a fermé la fenêtre (les fenêtres du jeu disparues, ou une autre fenêtre devenue active), et ce que KWin nomme une fois le jeu fermé. (Si « Fermer avec le jeu » est coché, Exile Market se ferme 5 secondes plus tard : c'est normal.)

Sur un seul écran : débranche ou désactive ton deuxième écran, relance le jeu en **plein écran fenêtré**, et relance aussi Exile Market (son journal redit alors la classe de chaque fenêtre, la première fois qu'elle est active). Avant chaque test, bouge un peu la souris dans le jeu.

5. **La fenêtre reste ouverte** : **Ctrl+D** sur un objet, attends 5 secondes sans rien toucher, puis survole ses offres. Clique sur **« Show N stats »** pour l'épingler, ramène le curseur dans le jeu sans cliquer, et attends 5 secondes.
   ✅ La fenêtre s'ouvre et reste ouverte du début à la fin. La souris y marche, et la barre d'état dit « Les touches vont ici · Échap ou s'éloigner : retour au jeu », puis, après le clic, « Les touches vont ici · Échap ou clic ailleurs : retour au jeu ». Le journal n'écrit aucune ligne « The game was left ». ❌ Si la fenêtre se ferme toute seule : copie les lignes du journal autour, avec la ligne « The active window, of class …, isn't the game » s'il y en a une.

6. **Alt+Tab** : **Ctrl+D** sur un objet, attends que la barre d'état dise « Les touches vont ici… », puis **Alt+Tab** vers Kate et tape quelques lettres. Reviens au jeu par **Alt+Tab**, appuie sur `1`, puis fais **Ctrl+D** sur un objet et survole la fenêtre.
   ✅ À l'Alt+Tab, la fenêtre se ferme, Kate reste devant (le jeu ne revient pas par-dessus) et les lettres s'y écrivent. Revenu dans le jeu, `1` boit le flacon ; le Ctrl+D rouvre la fenêtre, et après un instant la souris y marche.

7. **Tes propres scénarios** : ce que tu veux essayer d'autre (« Voir sur l'échange » depuis la fenêtre, plusieurs Alt+Tab de suite, la fenêtre principale réduite, le jeu qui plante la fenêtre ouverte…).
   ✅ Rien d'étrange ; sinon, décris ce que tu as fait et ce que tu as vu, avec le journal.

Le jeu fermé n'est pas testé sur un seul écran : la fenêtre y est la fenêtre active, donc Alt+F4 n'y ferme rien, et le curseur qui s'éloigne, ou un clic dans le jeu, ferme d'abord la fenêtre.

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. Alt+Tab | | |
| 2. Alt+Tab juste après Ctrl+D | | |
| 3. Capture par zone | | |
| 4. Le jeu fermé | | |
| 5. La fenêtre reste ouverte (un seul écran) | | |
| 6. Alt+Tab (un seul écran) | | |
| 7. Tes propres scénarios | | |
