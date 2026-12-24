# Voile sur le jeu pendant que la fenêtre est épinglée, sous Windows (20c5d) : les tests

## Pourquoi

Une fois épinglée par un clic ou un tour de molette, la fenêtre par-dessus le jeu restait jusqu'à un clic hors d'elle, et ce clic atteignait aussi le jeu (un objet ramassé, le personnage déplacé). Un voile couvre maintenant le jeu tant qu'elle est épinglée : le clic dessus ferme la fenêtre et n'atteint plus le jeu, ni à l'appui ni au relâchement. Échap est pris au jeu le temps de l'épinglage, pour fermer la fenêtre plutôt que les panneaux du jeu, et Ctrl+D ferme la fenêtre puis l'ouvre sur l'objet sous le curseur. Une sonde a bien marché le 2026-12-24 (un seul écran de 1920 × 1080 à 125 %), avec un flash noir au premier épinglage ; le code final, lui, n'a jamais tourné sous Windows. Fais les tests d'affilée. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche (une capture d'écran aide). Renvoie ensuite le tableau et le fichier de log.

## Avant

1. Ferme Exile Market, et Exiled Exchange 2 s'il tourne : il prend aussi Ctrl+D.
2. Télécharge la nouvelle archive Windows `exile-market-windows-x64.zip` (lien donné par le propriétaire ; il faut être connecté à un compte GitHub pour la télécharger), décompresse-la, puis lance `exile-market.exe`. Si Windows SmartScreen bloque : « Informations complémentaires », puis « Exécuter quand même ».
3. Dans les réglages (l'engrenage), sous **Hotkey** (« Raccourci »), laisse **Close when the cursor moves away** (« Fermer quand le curseur s'éloigne ») coché.
4. Lance Path of Exile 2 en **plein écran fenêtré** (pas en plein écran exclusif), **sans** le lancer en administrateur, et va dans ton repaire, avec un flacon sur la touche `1`, l'inventaire ouvert.
5. Le log est dans `%LOCALAPPDATA%\exile-market\data\exile-market.log` (colle ce chemin dans la barre d'adresse de l'Explorateur). Il est écrit au fur et à mesure, et remplacé à chaque lancement d'Exile Market (le précédent devient `exile-market.previous.log`).

« Épingler » veut dire : **Ctrl+D** sur un objet rare, puis un clic sur **« Show N stats »** (« Afficher N stats ») dans la fenêtre.

## Les tests

1. **Le voile, et le clic dessus** : juste après le lancement d'Exile Market, épingle la fenêtre (c'est le premier épinglage de la session). Promène le curseur sur le jeu. Place-le sur un autre objet de l'inventaire, appuie sur le bouton gauche, garde-le enfoncé une seconde, puis relâche. Appuie sur `1`, puis clique une fois de plus sur un objet de l'inventaire, et repose-le. Épingle de nouveau, et fais un clic droit sur un objet. Épingle une dernière fois, et clique sur le sol, loin de la fenêtre.
   ✅ Au clic dans la fenêtre, le jeu s'assombrit un peu (20 % de noir), d'un coup, sans flash noir, même à ce premier épinglage ; la fenêtre, elle, n'est pas assombrie. Le log dit « A click in the window over the game pins it », « The veil shows over the game », puis « Esc is taken from the game while the window over it is pinned ». À l'appui sur l'objet, la fenêtre et le voile se ferment tout de suite, sans attendre le relâchement. L'objet n'est pas ramassé, ni à l'appui ni au relâchement, et le personnage n'a pas bougé. Le log dit « A press of the left button on the veil over the game was taken from the game », « A click in the game closes the pinned window over the game », « The veil over the game hides », « Esc is given back to the game », puis, au relâchement, « The release of the left button on the veil over the game was taken from the game ». `1` boit le flacon (le jeu a gardé le clavier), et le clic suivant ramasse l'objet, comme d'habitude. Le clic droit n'utilise pas l'objet (le log dit « right » au lieu de « left »), et le clic sur le sol ne déplace pas le personnage. Note dans la remarque la taille de ton écran et sa mise à l'échelle (100 %, 125 %, 150 %), un flash ou un clignotement, et un voile qui déborde du jeu ou n'en couvre qu'une partie.

2. **Ctrl+D et Échap pendant l'épinglage** : épingle la fenêtre, amène le curseur sur un autre objet, sans cliquer, et appuie sur **Ctrl+D**. Fais-le trois fois de suite, d'un objet à l'autre, en épinglant la fenêtre à chaque fois. Épingle encore, puis appuie sur **Échap**, et une seconde plus tard sur **Échap** encore. Rouvre l'inventaire, **Ctrl+D** sur un objet et, cette fois sans cliquer dans la fenêtre, appuie sur **Échap**.
   ✅ À chaque Ctrl+D, la fenêtre et le voile se ferment, puis la fenêtre s'ouvre sur l'objet sous le curseur (son nom dans la fenêtre est le sien, pas celui de l'objet d'avant), d'un seul Ctrl+D ; elle n'est plus épinglée (pas de voile, elle se ferme quand le curseur s'éloigne). Le log dit « Copy requested by the price-check hotkey from the window… », « The price-check hotkey closes the pinned window over the game », « The veil over the game hides », puis « Esc is given back to the game ». Épinglée, le premier Échap ferme la fenêtre et le voile, et l'inventaire du jeu reste ouvert ; le log dit « Esc closes the pinned window over the game », « The veil over the game hides », puis « Esc is given back to the game ». Le second Échap ferme l'inventaire. Sans épinglage, Échap va au jeu, qui ferme son inventaire (la fenêtre se ferme quand le curseur s'éloigne). Note dans la remarque, si la fenêtre s'ouvre sur le mauvais objet ou ne s'ouvre pas, combien de fois sur trois.

3. **Un champ en cours de saisie** : **Ctrl+D** sur un objet rare, clique dans un champ **min** d'une ligne, tape `5`, puis appuie deux fois sur **Échap**, à une seconde d'écart. Rouvre la fenêtre de la même façon, clique dans un champ **min**, tape `5`, puis clique sur un objet de l'inventaire, à travers le voile, et appuie aussitôt sur `1`.
   ✅ Le clic dans le champ épingle la fenêtre (le voile s'affiche) et les touches vont à la fenêtre : sa barre d'état dit « Keys go to this window · Enter or Esc: back to the game » (« Les touches vont dans cette fenêtre · Entrée ou Échap : retour au jeu »). Le premier Échap quitte le champ (la fenêtre et le voile restent), le second ferme la fenêtre et le voile, et l'inventaire du jeu reste ouvert. Au clic sur le voile, la fenêtre et le voile se ferment, l'objet n'est pas ramassé, et `1` boit le flacon tout de suite, sans autre clic ; le log dit « A click in the game closes the pinned window over the game », puis « The window over the game, left, gave the focus back to the game ». Si `1` ne fait rien tant que tu n'as pas cliqué dans le jeu, note-le, avec la ligne du log qui suit le clic.

4. **Tes propres scénarios** : ce que tu veux essayer d'autre (un double-clic sur le voile, dont le second clic va au jeu ; la molette et les boutons latéraux de la souris sur le voile, qui vont au jeu ; un clic du milieu ; la fenêtre épinglée par la molette ; **Alt+Tab** pendant l'épinglage, en regardant si le voile figure parmi les fenêtres proposées ; Échap dans une autre application juste après avoir quitté le jeu ; **Maj+Échap** pendant l'épinglage, qui va au jeu ; Ctrl+D sur une case vide pendant l'épinglage ; le jeu en fenêtre plutôt qu'en plein écran fenêtré ; un second écran…).
   ✅ Rien d'étrange, jamais de voile qui reste sur le jeu une fois la fenêtre fermée, et jamais d'Échap qui ne répond plus, dans le jeu ou ailleurs, une fois la fenêtre fermée ; sinon, décris ce que tu as fait et ce que tu as vu, avec le log.

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. Le voile, et le clic dessus | | |
| 2. Ctrl+D et Échap pendant l'épinglage | | |
| 3. Un champ en cours de saisie | | |
| 4. Tes propres scénarios | | |
