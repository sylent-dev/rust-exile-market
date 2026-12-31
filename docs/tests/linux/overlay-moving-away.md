# Fenêtre par-dessus le jeu fermée quand le curseur s'éloigne (20c4) : les tests

## Pourquoi

Avant, la fenêtre par-dessus le jeu ne se fermait que sur un clic hors d'elle, et ce clic atteignait aussi le jeu (un objet ramassé, le personnage déplacé). Elle se ferme maintenant toute seule quand le curseur s'éloigne, comme une infobulle, avec un réglage pour retrouver la fermeture d'avant. Les tests vérifient qu'elle se ferme quand il faut, qu'elle reste quand tu vas vers elle, et qu'un clic ou la molette dedans la garde. Trois valeurs sont à juger d'après ce que tu ressens dans ton jeu : la distance autour de l'objet (deux cases d'inventaire), la marge autour de la fenêtre (une case et demie) et le délai une fois sorti de cette zone (0,3 seconde). Fais les tests d'affilée ; un ✅ suffit quand ça marche, détaille seulement ce qui cloche.

Le voile qui retient le clic une fois la fenêtre épinglée a son propre guide ([Voile sur le jeu](overlay-veil.md), étapes 20c5b et 20c5c) : le clic qui ferme une fenêtre épinglée n'atteint plus le jeu.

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

4. Ouvre **Kate** (une application KDE, donc une fenêtre Wayland), en plein écran sur l'écran où le jeu n'est pas.
5. Lance le jeu en **plein écran fenêtré**, dans ton repaire, avec un flacon sur la touche `1`, l'inventaire ouvert.

## Les tests

Sur ton installation habituelle, à deux écrans :

1. **S'éloigner la ferme, aller vers elle la garde** : **Ctrl+D** sur un objet du milieu de l'inventaire et, sans cliquer, laisse le curseur dessus 3 secondes, puis éloigne-le de trois ou quatre cases dans l'inventaire (pas vers la fenêtre). **Ctrl+D** de nouveau, puis amène le curseur droit dans la fenêtre, à ta vitesse normale, et survole ses offres. Sors-le d'une case à peine, du côté opposé à l'objet, et laisse-le là 3 secondes. Éloigne-le ensuite de trois ou quatre cases et reviens aussitôt, puis éloigne-le pour de bon.
   ✅ La fenêtre reste tant que le curseur est à moins de deux cases de l'objet, et se ferme un court instant (0,3 seconde) après qu'il est allé plus loin ; le journal dit « The pointer moved away: the window over the game closes ». Elle reste pendant le trajet vers elle, tant que le curseur y est, tant qu'il est juste à côté (à moins d'une case et demie de chacun de ses bords), et quand il va plus loin pour revenir aussitôt ; elle se ferme quand il s'éloigne pour de bon, avec la même ligne du journal. Refais le trajet depuis un objet du haut puis du bas de l'inventaire, en visant le haut puis le bas de la fenêtre, et note dans la remarque ce que tu ressens : la fenêtre perdue sans le vouloir (zone trop étroite, délai trop court) ou qui traîne (trop large, trop long).

2. **Un clic ou la molette l'épingle** : **Ctrl+D** sur un objet rare, va dans la fenêtre et clique sur **« Show N stats »**, puis éloigne le curseur à l'autre bout du jeu, sans cliquer, et attends 3 secondes. Clique ensuite dans le jeu, sur le sol. Recommence avec un autre **Ctrl+D**, en tournant la molette au-dessus de la fenêtre au lieu d'y cliquer.
   ✅ Après le clic comme après le tour de molette, la fenêtre reste ouverte où que le curseur aille, et le clic dans le jeu la ferme. Le journal dit « A click in the window over the game pins it » au premier essai, « A turn of the wheel in the window over the game pins it » au second.

3. **Le réglage décoché** : dans les réglages (l'engrenage), onglet **General** (« Général »), sous **Hotkey** (« Raccourci »), décoche **Close when the cursor moves away** (« Fermer quand le curseur s'éloigne »). **Ctrl+D** sur un objet, éloigne le curseur, attends 3 secondes, puis clique dans le jeu. Recoche la case, puis **Ctrl+D** sur un objet et éloigne le curseur.
   ✅ La case est sous « Price check in the game », cochée au départ, avec sa ligne pâle « The window over the game closes once the cursor moves away; a click in it keeps it until a click outside. » (en français : « La fenêtre par-dessus le jeu se ferme dès que le curseur s'éloigne ; un clic dedans la garde jusqu'à un clic ailleurs. »). Décochée, la fenêtre reste jusqu'au clic dans le jeu, comme avant, et `~/.config/exile-market/settings.toml` dit `closes_when_cursor_moves_away = false` sous `[hotkey]`. Recochée, la fenêtre suivante se ferme de nouveau quand le curseur s'éloigne.

4. **Vers une fenêtre Wayland sur l'autre écran** (jamais essayé) : **Ctrl+D** sur un objet de la colonne la plus proche de l'autre écran (dans l'inventaire si cet écran est à droite du jeu, dans le coffre s'il est à gauche), puis amène le curseur droit sur Kate, sans cliquer, et attends 3 secondes. Clique ensuite dans Kate.
   ✅ D'après la règle, la fenêtre se ferme 0,3 seconde après que le curseur a quitté la zone autour de l'objet. Mais X11 ne suit peut-être plus le curseur au-dessus de Kate : s'il change d'écran sans être sorti de la zone, la fenêtre peut rester. Note dans la remarque ce que tu vois : fermée en chemin, ou restée ouverte tant que le curseur est sur Kate. Le clic dans Kate la ferme dans tous les cas (le jeu est quitté).

Sur un seul écran : débranche ou désactive ton deuxième écran, puis relance le jeu en **plein écran fenêtré** et Exile Market. Avant le test, bouge un peu la souris dans le jeu.

5. **Un seul écran** : **Ctrl+D** sur un objet rare, attends que la barre d'état de la fenêtre dise « Les touches vont ici… », puis éloigne le curseur sans cliquer, attends que la fenêtre se ferme et appuie sur `1`. **Ctrl+D** de nouveau, attends de nouveau cette ligne, puis va dans la fenêtre, clique sur **« Show N stats »**, éloigne le curseur, attends 3 secondes, puis appuie sur **Échap** et sur `1`.
   ✅ La barre d'état dit d'abord « Les touches vont ici · Échap ou s'éloigner : retour au jeu ». Le curseur éloigné, la fenêtre se ferme et `1` boit le flacon tout de suite, sans clic (le jeu est redevenu la fenêtre active) ; le journal dit « The pointer moved away: the window over the game closes », puis « The game is made the active window again, in place of the window over the game » (sans cette seconde ligne, c'est le bureau qui a rendu la main au jeu : note-le). Après le clic dans la fenêtre, la barre d'état dit « Les touches vont ici · Échap ou clic ailleurs : retour au jeu » et la fenêtre reste où que le curseur aille ; Échap la ferme, le journal redit « The game is made the active window again… », et `1` boit le flacon.

6. **Tes propres scénarios** : ce que tu veux essayer d'autre (un objet du coffre, un objet au milieu de l'écran chez un marchand, la fenêtre ouverte sous le curseur, Ctrl+D sur un autre objet pendant qu'elle est ouverte ou épinglée, un champ min ou max, des gestes rapides ; sur un seul écran, deux Ctrl+D d'affilée sur deux objets éloignés, pour voir si le court moment où la souris ne marche pas encore dans la nouvelle fenêtre gêne…).
   ✅ Rien d'étrange ; sinon, décris ce que tu as fait et ce que tu as vu, avec le journal.

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. S'éloigner la ferme, aller vers elle la garde | | |
| 2. Un clic ou la molette l'épingle | | |
| 3. Le réglage décoché | | |
| 4. Vers une fenêtre Wayland sur l'autre écran | | |
| 5. Un seul écran | | |
| 6. Tes propres scénarios | | |
