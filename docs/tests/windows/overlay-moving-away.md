# Fenêtre par-dessus le jeu fermée quand le curseur s'éloigne, sous Windows (20c4) : les tests

Pour le testeur Windows. Avant, la fenêtre par-dessus le jeu ne se fermait que sur un clic hors d'elle, et ce clic atteignait aussi le jeu. Elle se ferme maintenant toute seule quand le curseur s'éloigne, comme une infobulle, avec un réglage pour retrouver la fermeture d'avant. Ce code n'a jamais tourné sous Windows : les tests vérifient que la fenêtre se ferme quand il faut, qu'elle reste quand tu vas vers elle, et qu'un clic ou la molette dedans la garde. Fais les tests d'affilée. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche (une capture d'écran aide). Renvoie ensuite le tableau et le fichier de log.

Une fois la fenêtre épinglée, un voile assombrit le jeu et retient le clic qui la ferme : ses tests sont dans le guide [overlay-veil](overlay-veil.md).

## Avant

1. Ferme Exiled Exchange 2 s'il tourne : il prend aussi Ctrl+D.
2. Télécharge l'archive Windows `exile-market-windows-x64.zip` (lien donné par le propriétaire ; il faut être connecté à un compte GitHub pour la télécharger), décompresse-la, puis lance `exile-market.exe`. Si Windows SmartScreen bloque : « Informations complémentaires », puis « Exécuter quand même ».
3. Lance Path of Exile 2 en **plein écran fenêtré** (pas en plein écran exclusif), **sans** le lancer en administrateur, et va dans ton repaire, l'inventaire ouvert.
4. Le log est dans `%LOCALAPPDATA%\exile-market\data\exile-market.log` (colle ce chemin dans la barre d'adresse de l'Explorateur).

## Les tests

1. **S'éloigner la ferme, aller vers elle la garde** : **Ctrl+D** sur un objet du milieu de l'inventaire et, sans cliquer, laisse le curseur dessus 3 secondes, puis éloigne-le de trois ou quatre cases dans l'inventaire (pas vers la fenêtre). **Ctrl+D** de nouveau, puis amène le curseur droit dans la fenêtre, à ta vitesse normale, et survole ses offres. Sors-le d'une case à peine, du côté opposé à l'objet, et laisse-le là 3 secondes. Éloigne-le ensuite de trois ou quatre cases et reviens aussitôt, puis éloigne-le pour de bon.
   ✅ La fenêtre reste tant que le curseur est à moins de deux cases de l'objet, et se ferme un court instant (0,3 seconde) après qu'il est allé plus loin ; le log dit « The pointer moved away: the window over the game closes ». Elle reste pendant le trajet vers elle, tant que le curseur y est, tant qu'il est juste à côté (à moins d'une case et demie de chacun de ses bords), et quand il va plus loin pour revenir aussitôt ; elle se ferme quand il s'éloigne pour de bon, avec la même ligne du log. Aucun clic n'a été nécessaire, et le personnage n'a pas bougé. Note dans la remarque la taille de ton écran et sa mise à l'échelle (100 %, 125 %, 150 %), et si la fenêtre s'est fermée en chemin ou a traîné.

2. **Un clic ou la molette l'épingle** : **Ctrl+D** sur un objet rare, va dans la fenêtre et clique sur **« Show N stats »**, puis éloigne le curseur à l'autre bout du jeu, sans cliquer, attends 3 secondes et appuie deux fois sur `I`. Clique ensuite dans le jeu, sur le sol. Recommence avec un autre **Ctrl+D**, en tournant la molette au-dessus de la fenêtre au lieu d'y cliquer.
   ✅ Après le clic comme après le tour de molette, le jeu s'assombrit un peu (le voile) et la fenêtre reste ouverte où que le curseur aille ; `I` ferme puis rouvre l'inventaire (le jeu a repris le clavier), et le clic dans le jeu ferme la fenêtre et le voile, sans déplacer le personnage. Le log dit « A click in the window over the game pins it » au premier essai, « A turn of the wheel in the window over the game pins it » au second. Si la molette ne fait rien dans la fenêtre, note-le : Windows peut l'envoyer au jeu, selon son réglage de la souris qui fait défiler les fenêtres inactives sous le curseur.

3. **Le réglage décoché** : dans les réglages (l'engrenage), onglet **General** (« Général »), sous **Hotkey** (« Raccourci »), décoche **Close when the cursor moves away** (« Fermer quand le curseur s'éloigne »). **Ctrl+D** sur un objet, éloigne le curseur, attends 3 secondes, puis clique dans le jeu. Recoche la case, puis **Ctrl+D** sur un objet et éloigne le curseur.
   ✅ La case est sous « Price check in the game », cochée au départ, avec sa ligne pâle « The window over the game closes once the cursor moves away; a click in it keeps it until a click outside. » (en français : « La fenêtre par-dessus le jeu se ferme dès que le curseur s'éloigne ; un clic dedans la garde jusqu'à un clic ailleurs. »). Décochée, la fenêtre reste jusqu'au clic dans le jeu, comme avant (sans voile : ce clic atteint aussi le jeu), et `%APPDATA%\exile-market\config\settings.toml` dit `closes_when_cursor_moves_away = false` sous `[hotkey]`. Recochée, la fenêtre suivante se ferme de nouveau quand le curseur s'éloigne.

4. **Tes propres scénarios** : ce que tu veux essayer d'autre (un objet du coffre, un objet au milieu de l'écran chez un marchand, la fenêtre ouverte sous le curseur, Ctrl+D sur un autre objet pendant qu'elle est ouverte ou épinglée, un champ min ou max, un second écran, un écran tactile…).
   ✅ Rien d'étrange ; sinon, décris ce que tu as fait et ce que tu as vu, avec le log.

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. S'éloigner la ferme, aller vers elle la garde | | |
| 2. Un clic ou la molette l'épingle | | |
| 3. Le réglage décoché | | |
| 4. Tes propres scénarios | | |
