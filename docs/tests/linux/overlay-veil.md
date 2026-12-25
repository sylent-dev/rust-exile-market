# Voile sur le jeu pendant que la fenêtre est épinglée (20c5b, 20c5c) : les tests

## Pourquoi

Une fois épinglée par un clic ou un tour de molette, la fenêtre par-dessus le jeu restait jusqu'à un clic hors d'elle, et ce clic atteignait aussi le jeu (un objet ramassé, le personnage déplacé). Un voile couvre maintenant le jeu tant qu'elle est épinglée : il prend ce clic en entier, l'appui et le relâchement. Comme le voile cache le curseur au jeu, Ctrl+D ferme d'abord la fenêtre et le voile, puis copie l'objet sous le curseur ; et sur deux écrans, où le jeu garde le clavier, Échap est pris au jeu le temps de l'épinglage, pour fermer la fenêtre plutôt que les panneaux du jeu. Un premier essai sur deux écrans a bien marché le 2026-12-24 (un clic sur le voile, deux Ctrl+D et un Échap pendant l'épinglage) ; restent jamais essayés la fenêtre principale réduite, la case vide et un seul écran. Fais les tests d'affilée ; un ✅ suffit quand ça marche, détaille seulement ce qui cloche.

## Avant

1. Ferme Exile Market et Exiled Exchange 2 (il prend Ctrl+D lui aussi).
2. Dans Konsole (pas dans le terminal de VS Code : son bac à sable Flatpak n'a pas X11), dans le dossier du projet, sur la branche à tester :

   ```
   cargo run --release
   ```

3. Dans un second onglet de Konsole, suis le journal (`-F` suit le nouveau fichier à chaque lancement d'Exile Market) :

   ```
   tail -F ~/.local/state/exile-market/exile-market.log
   ```

4. Dans les réglages (l'engrenage), onglet **General** (« Général »), sous **Hotkey** (« Raccourci »), laisse **Close when the cursor moves away** (« Fermer quand le curseur s'éloigne ») coché.
5. Lance le jeu en **plein écran fenêtré**, dans ton repaire, avec un flacon sur la touche `1`, l'inventaire ouvert.

## Les tests

Sur ton installation habituelle, à deux écrans :

1. **Le voile, et le clic dessus** : **Ctrl+D** sur un objet rare, va dans la fenêtre et clique sur **« Show N stats »**. Promène le curseur sur le jeu, puis sur l'autre écran, et reviens. Place-le sur un autre objet de l'inventaire, appuie sur le bouton gauche, garde-le enfoncé une demi-seconde, puis relâche. Appuie sur `1`. Clique enfin une fois de plus sur un objet de l'inventaire.
   ✅ Au clic dans la fenêtre, le jeu s'assombrit un peu (20 % de noir), d'un coup ; la fenêtre et l'autre écran ne sont pas assombris. Le journal dit « A click in the window over the game pins it », « The veil shows over the game », puis « Esc is taken from the game while the window over it is pinned ». À l'appui sur l'objet, la fenêtre se ferme ; le voile reste tant que le bouton est enfoncé et part au relâchement. L'objet n'est pas ramassé et le personnage n'a pas bougé. Le journal dit « A click in the game closes the pinned window over the game », puis « Esc is given back to the game », et au relâchement du bouton « The veil over the game hides ». `1` boit le flacon (le jeu a gardé le clavier), et le dernier clic ramasse l'objet, comme d'habitude. Note dans la remarque : un voile qui apparaît ou disparaît en fondu plutôt que d'un coup, un clignotement, et l'allure du curseur au-dessus du voile (celui du jeu, ou une flèche du bureau).

2. **Ctrl+D pendant l'épinglage** : **Ctrl+D** sur un objet, clique dans la fenêtre pour l'épingler, puis amène le curseur sur un autre objet, sans cliquer, et appuie sur **Ctrl+D**. Fais-le cinq fois de suite, d'un objet à l'autre, en épinglant la fenêtre à chaque fois ; une des cinq fois, appuie sur Ctrl+D dès que le curseur arrive sur l'objet. Réduis ensuite la fenêtre principale d'Exile Market (son bouton –), retourne dans le jeu et fais-le une sixième fois, puis rouvre-la. Enfin, épingle encore la fenêtre et fais **Ctrl+D** sur une case vide de l'inventaire.
   ✅ À chaque fois, la fenêtre et le voile se ferment, puis la fenêtre s'ouvre sur l'objet sous le curseur (son nom dans la fenêtre est le sien, pas celui de l'objet d'avant), d'un seul Ctrl+D ; elle n'est plus épinglée (pas de voile, elle se ferme quand le curseur s'éloigne). Le journal dit « The price-check hotkey closes the pinned window over the game », puis « The veil over the game is gone from under the pointer after N ms: the keys of the copy leave 50 ms later », puis « Copy sent by the price-check hotkey… ». La fenêtre principale réduite, le résultat est le même ; N peut y être plus grand (Exile Market y voit l'appui jusqu'à 200 ms plus tard). Sur la case vide, la fenêtre et le voile se ferment, rien ne s'ouvre, et deux secondes plus tard le journal dit « No item came from the price-check hotkey (an empty cell?) ». Note dans la remarque le plus grand N du journal, celui de la fois où la fenêtre principale était réduite, et, si la fenêtre s'ouvre sur le mauvais objet ou ne s'ouvre pas, combien de fois sur six : le jeu n'aurait alors pas revu le curseur à temps, et l'attente avant la copie serait à allonger.

3. **Échap pendant l'épinglage** : l'inventaire ouvert, **Ctrl+D** sur un objet et, sans cliquer dans la fenêtre, appuie sur **Échap**. Rouvre l'inventaire, **Ctrl+D** sur un objet rare, clique sur **« Show N stats »**, puis appuie sur **Échap**, et une seconde plus tard sur **Échap** encore. Rouvre l'inventaire, **Ctrl+D** sur un objet rare, clique dans un champ **min** d'une ligne, tape `5`, puis appuie deux fois sur **Échap**, à une seconde d'écart.
   ✅ Sans épinglage, Échap va au jeu, qui ferme son inventaire (la fenêtre se ferme quand le curseur s'éloigne). Épinglée, le premier Échap ferme la fenêtre et le voile, et l'inventaire du jeu reste ouvert ; le journal dit « Esc closes the pinned window over the game », puis « Esc is given back to the game ». Le second Échap ferme l'inventaire. Avec le champ, le premier Échap quitte le champ (la fenêtre et le voile restent), le second ferme la fenêtre et le voile, et l'inventaire reste ouvert.

Sur un seul écran : débranche ou désactive ton deuxième écran, puis relance le jeu en **plein écran fenêtré** et Exile Market. Avant le test, bouge un peu la souris dans le jeu.

4. **Un seul écran** : **Ctrl+D** sur un objet rare, attends que la barre d'état de la fenêtre dise « Les touches vont ici… », puis clique sur **« Show N stats »**. Clique sur un objet de l'inventaire, à travers le voile, puis appuie sur `1`. **Ctrl+D** de nouveau, attends cette ligne, épingle la fenêtre, amène le curseur sur un autre objet et appuie sur **Ctrl+D**. Attends encore la ligne, clique dans la fenêtre, puis appuie sur **Échap** et sur `1`.
   ✅ Épinglée, le voile couvre le jeu et la barre d'état dit « Les touches vont ici · Échap ou clic ailleurs : retour au jeu ». Le clic sur le voile ferme la fenêtre et le voile, sans ramasser l'objet, et `1` boit le flacon tout de suite, sans autre clic ; le journal dit « A click in the game closes the pinned window over the game », puis « The game is made the active window again, in place of the window over the game » (sans cette seconde ligne, c'est le bureau qui a rendu la main au jeu : note-le). Le Ctrl+D sur l'autre objet ferme la fenêtre et la rouvre sur lui ; pendant une seconde ou deux les touches vont encore au jeu, puis la barre d'état redit « Les touches vont ici… », comme à une première ouverture. Échap ferme la fenêtre et le voile, et `1` boit le flacon.

5. **Tes propres scénarios** : ce que tu veux essayer d'autre (la molette et le clic droit sur le voile, qui ne doivent rien faire dans le jeu ; un clic très bref ; la fenêtre épinglée par la molette ; Ctrl+D avec le curseur resté dans la fenêtre épinglée ; un clic sur l'autre écran ou Alt+Tab pendant l'épinglage ; Échap avec l'infobulle d'une offre ouverte ; le jeu en fenêtre plutôt qu'en plein écran fenêtré…).
   ✅ Rien d'étrange, et jamais de voile qui reste sur le jeu une fois la fenêtre fermée ; sinon, décris ce que tu as fait et ce que tu as vu, avec le journal.

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. Le voile, et le clic dessus | | |
| 2. Ctrl+D pendant l'épinglage | | |
| 3. Échap pendant l'épinglage | | |
| 4. Un seul écran | | |
| 5. Tes propres scénarios | | |
