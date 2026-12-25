# Fenêtre par-dessus le jeu fermée quand on quitte le jeu, sous Windows (22ab3) : les tests

Pour le testeur Windows. Avant, la fenêtre par-dessus le jeu ne se fermait que sur un clic hors d'elle : après Alt+Tab, elle restait par-dessus l'autre fenêtre jusqu'au premier clic. Elle se ferme maintenant dès que le jeu est quitté : une autre fenêtre au premier plan (Alt+Tab, la fenêtre principale d'Exile Market, le navigateur), ou le jeu fermé. Les tests vérifient qu'elle se ferme quand il faut, et surtout qu'elle ne se ferme pas toute seule dans le jeu (à part quand le curseur s'éloigne, étape 20c, guide [overlay-moving-away](overlay-moving-away.md)). Fais les tests d'affilée. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche. Renvoie ensuite le tableau et le fichier de log.

## Avant

1. Ferme Exile Market, et Exiled Exchange 2 s'il tourne : il prend aussi Ctrl+D.
2. Télécharge la nouvelle archive Windows `exile-market-windows-x64.zip` (lien donné par le propriétaire ; il faut être connecté à un compte GitHub pour la télécharger), décompresse-la, puis lance `exile-market.exe`. Si Windows SmartScreen bloque : « Informations complémentaires », puis « Exécuter quand même ».
3. Ouvre un navigateur sur une page qui a un champ de texte (un moteur de recherche).
4. Lance Path of Exile 2 en **plein écran fenêtré** (pas en plein écran exclusif), **sans** le lancer en administrateur, et va dans ton repaire, avec un flacon sur la touche `1`.
5. Le log est dans `%LOCALAPPDATA%\exile-market\data\exile-market.log` (colle ce chemin dans la barre d'adresse de l'Explorateur). Il est écrit au fur et à mesure, et remplacé à chaque lancement d'Exile Market (le précédent devient `exile-market.previous.log`).

## Les tests

1. **Dans le jeu, puis Alt+Tab** : **Ctrl+D** sur un objet rare, clique sur **« Show N stats »**, coche une case, puis attends 5 secondes sans rien toucher. Clique ensuite dans le champ **min** d'une stat qui a une fourchette et tape `999`, sans appuyer sur Entrée. Fais **Alt+Tab** vers le navigateur, clique dans son champ de texte et tape quelques lettres. Reviens au jeu par **Alt+Tab**, appuie sur `1`, puis fais **Ctrl+D** sur le même objet rare.
   ✅ Tant que tu es dans le jeu, la fenêtre reste ouverte (le clic, qui l'épingle et affiche le voile sur le jeu, la case, les 5 secondes, le champ). À l'Alt+Tab, elle se ferme, et le voile avec elle, dès que le sélecteur de fenêtres de Windows s'affiche, sans clic, et les lettres s'écrivent dans le navigateur. Le log dit « The game was left: the window over the game closes ». Revenu dans le jeu, `1` boit le flacon, et le Ctrl+D rouvre la fenêtre, où le champ min ne montre pas `999`, mais le plus grand nombre que la stat accepte (reclique sur « Show N stats » s'il le faut). ❌ Si la fenêtre se ferme toute seule dans le jeu : copie les lignes du log autour, avec les lignes « The foreground window, of class …, isn't the game ».

2. **Alt+Tab juste après Ctrl+D** : amène le curseur sur un autre objet (la fenêtre se ferme en chemin, sauf si tu l'as épinglée), puis fais **Ctrl+D** dessus et, aussitôt (moins d'une demi-seconde), **Alt+Tab** vers le navigateur. Passe ensuite, par **Alt+Tab**, à la fenêtre principale d'Exile Market.
   ✅ Aucune fenêtre ne reste par-dessus le navigateur, ni par-dessus la fenêtre principale, qui montre l'objet. Le log dit « The game was left: the window over the game closes » (l'objet est arrivé avant l'Alt+Tab) ou « The game was left: the item of the price-check hotkey only shows in the main window » (après).

3. **Le jeu fermé** : **Ctrl+D** sur un objet, puis, la fenêtre ouverte, sans cliquer ni bouger la souris, **Alt+F4** : le jeu se ferme.
   ✅ La fenêtre par-dessus le jeu disparaît avec le jeu, en une seconde au plus, sans clic et sans attendre 5 secondes. Le log dit « The game was left: the window over the game closes » et « The windows of Path of Exile 2 are gone », dans un ordre ou dans l'autre : recopie dans la remarque les lignes du log à partir de l'Alt+F4, dans leur ordre, avec la ligne « The window over the game can't give the focus back to the game… » s'il y en a une. (Si « Close with the game » est coché, Exile Market se ferme environ 5 secondes plus tard : c'est normal.)

4. **Tes propres scénarios** : relance le jeu (et Exile Market, s'il s'est fermé avec lui), puis essaie ce que tu veux d'autre (« Check on trade » depuis la fenêtre, la touche Windows, une capture d'écran par **Windows+Maj+S** la fenêtre ouverte, plusieurs Alt+Tab de suite, la fenêtre principale réduite, un second écran…).
   ✅ Rien d'étrange ; sinon, décris ce que tu as fait et ce que tu as vu, avec le log.

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. Dans le jeu, puis Alt+Tab | | |
| 2. Alt+Tab juste après Ctrl+D | | |
| 3. Le jeu fermé | | |
| 4. Tes propres scénarios | | |
