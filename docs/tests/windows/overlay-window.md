# Fenêtre par-dessus le jeu sous Windows : les tests (14b3a)

Pour le testeur Windows. Fais les tests d'affilée. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche (une capture d'écran aide). Renvoie ensuite le tableau et le fichier de log.

Depuis l'étape 20c, la fenêtre se ferme toute seule quand le curseur s'éloigne de l'objet ou sort d'elle ; un clic dedans l'**épingle**, et un voile assombrit alors le jeu jusqu'à ce qu'elle se ferme : un clic sur ce voile la ferme sans atteindre le jeu (guides [overlay-moving-away](overlay-moving-away.md) et [overlay-veil](overlay-veil.md)).

## Avant

1. Ferme Exiled Exchange 2 s'il tourne : il prend aussi Ctrl+D.
2. Télécharge l'archive Windows `exile-market-windows-x64.zip` (lien donné par le propriétaire ; il faut être connecté à un compte GitHub pour la télécharger), décompresse-la, puis lance `exile-market.exe`. Si Windows SmartScreen bloque : « Informations complémentaires », puis « Exécuter quand même ».
3. Lance Path of Exile 2 en **plein écran fenêtré** (pas en plein écran exclusif), **sans** le lancer en administrateur, et va dans ton repaire.
4. Le log est dans `%LOCALAPPDATA%\exile-market\data\exile-market.log` (colle ce chemin dans la barre d'adresse de l'Explorateur).
5. Dans les réglages (l'engrenage), onglet **General** (« Général »), sous **Hotkey** (« Raccourci »), laisse **Close when the cursor moves away** (« Fermer quand le curseur s'éloigne ») coché.

## Les tests

1. **Inventaire** : ouvre l'inventaire, **Ctrl+D** sur un objet.
   ✅ Une fenêtre s'ouvre **juste à gauche de l'inventaire** (ni par-dessus, ni avec un trou), son haut à la hauteur du curseur, et le jeu garde la main : `I` ferme l'inventaire.

2. **Coffre** : ouvre le coffre, **Ctrl+D** sur un objet.
   ✅ La fenêtre passe **juste à droite du coffre**.

3. **Ctrl relâché vite** : fais une dizaine de Ctrl+D les plus brefs possible (Ctrl et D tapés presque ensemble), chacun sur un autre objet.
   ✅ La fenêtre s'ouvre à chaque fois sur le nouvel objet, et la feuille de personnage du jeu (touche `C`) ne s'ouvre jamais.

4. **Clic dans la fenêtre** : **Ctrl+D** sur un objet rare, va dans la fenêtre et clique sur **« Show N stats »**, puis appuie deux fois sur `I`.
   ✅ Les stats se déplient, la fenêtre grandit et reste ouverte, épinglée : le jeu s'assombrit un peu (le voile), pas la fenêtre. Le personnage ne bouge pas, et `I` ferme puis rouvre l'inventaire tout de suite (le jeu a repris le clavier).

5. **Case à cocher** : dans la fenêtre, décoche puis recoche une stat.
   ✅ La case change à chaque clic (aucun clic perdu).

6. **Clic dans le jeu** : la fenêtre encore ouverte depuis le test 5, bouge la souris quelques secondes dans le jeu sans cliquer, puis clique une fois dans le jeu, hors de la fenêtre, et bouge encore la souris quelques secondes.
   ✅ Le curseur suit la souris sans retard ni saccade, la fenêtre ouverte (le voile affiché) comme après sa fermeture ; le clic ferme la fenêtre et le voile, et le personnage ne bouge pas.

7. **Même objet** : refais **Ctrl+D** sur l'objet du test 4.
   ✅ La fenêtre se rouvre, ses stats toujours dépliées.

8. **Case vide** : amène le curseur sur une case vide de l'inventaire (la fenêtre se ferme en chemin), puis **Ctrl+D** sur cette case.
   ✅ Rien ne s'ouvre.

9. **Historique du presse-papiers** : appuie sur **Windows+V**.
   ✅ Le texte « Exile Market: copying an item from the game » n'y apparaît pas (si l'historique est désactivé, note-le simplement).

10. **Fenêtre principale réduite** : réduis la fenêtre principale d'Exile Market (son bouton –), retourne dans le jeu, **Ctrl+D** sur un objet, puis éloigne le curseur. **Ctrl+D** sur un objet rare, clique dans la fenêtre (sur **« Show N stats »**, par exemple), puis clique dans le jeu.
    ✅ La fenêtre par-dessus le jeu s'ouvre quand même, et se ferme quand le curseur s'éloigne. La seconde fois, le voile s'affiche au clic dans la fenêtre, et le clic dans le jeu ferme la fenêtre et le voile. L'application ne plante pas.

11. **Barre des tâches** : épingle la fenêtre par-dessus le jeu (**Ctrl+D** sur un objet, puis un clic dedans) pour qu'elle reste, et regarde la barre des tâches **sans quitter le jeu** : celle d'un second écran si elle y est affichée, ou passe le jeu en mode **fenêtré** le temps du test (un Alt+Tab fermerait la fenêtre) ; sinon, passe ce test. Ferme-la d'un clic dans le jeu, rouvre-la avec Ctrl+D sur un autre objet, et regarde encore.
    ✅ Une seule entrée Exile Market, les deux fois : ni la fenêtre par-dessus le jeu ni son voile n'en ajoutent une.

12. **Ctrl+C ferme la fenêtre** : épingle la fenêtre (**Ctrl+D** sur un objet, puis un clic dedans), puis fais **Ctrl+C** (pas D) sur un autre objet.
    ✅ La fenêtre par-dessus le jeu et son voile se ferment, et le nouvel objet s'affiche dans la fenêtre principale.

13. **Voir sur l'échange** : ouvre la fenêtre (Ctrl+D), puis clique sur la pastille **« Check on trade »** en haut à droite.
    ✅ Le navigateur s'ouvre **devant** le jeu, sur la recherche de l'objet (pas derrière, avec juste un clignotement dans la barre des tâches), et la fenêtre par-dessus le jeu se ferme, sans voile qui reste. Clique ensuite dans le jeu : il repasse devant le navigateur, et ses touches marchent (`I`).

14. **Alt+Tab** : **Ctrl+D** sur un objet, puis, la fenêtre ouverte et sans bouger la souris, maintiens Alt et appuie sur Tab.
    ✅ La fenêtre par-dessus le jeu se ferme dès que le sélecteur de fenêtres s'affiche. Relâche sur le jeu : la fenêtre reste fermée, et un Ctrl+D sur un objet la rouvre.

15. **Le jeu reste dessous** : **Ctrl+D** sur un objet rare, clique dans la fenêtre (sur **« Show N stats »**, ou une case à cocher), puis attends 5 secondes.
    ✅ La fenêtre reste visible par-dessus le jeu et par-dessus le voile : elle ne passe pas derrière, et n'est pas assombrie.

16. **Deux écrans** (seulement si tu as deux écrans à des échelles différentes, par exemple 100 % et 150 % dans Paramètres > Affichage) : mets la fenêtre principale d'Exile Market sur l'autre écran que le jeu, puis Ctrl+D sur un objet dans le jeu, et clique dans la fenêtre qui s'ouvre.
    ✅ La fenêtre est bien à côté de l'inventaire, à la bonne taille, et un clic dedans ne la ferme pas ; le voile qui s'affiche alors couvre tout le jeu, et lui seul (pas l'autre écran). Note aussi si, à son ouverture, elle saute d'une place à une autre ou chevauche l'inventaire un instant.

17. **Jeu en administrateur** (facultatif) : relance le jeu en administrateur (clic droit, « Exécuter en tant qu'administrateur »), puis Ctrl+D sur un objet.
    ✅ Note simplement ce qui se passe (rien, ou la fenêtre s'ouvre) ; puis relance le jeu normalement.

18. **Gestionnaire de presse-papiers** (facultatif, seulement si tu en utilises un, comme Ditto) : après quelques Ctrl+D, ouvre son historique.
    ✅ Note si le texte « Exile Market: copying an item from the game » y apparaît.

19. **Processeur** : ouvre le Gestionnaire des tâches (Ctrl+Maj+Échap). Dans le jeu, ouvre la fenêtre (Ctrl+D) et laisse-la ouverte une dizaine de secondes sans cliquer ni bouger la souris, puis regarde la colonne Processeur d'Exile Market.
    ✅ Elle reste basse (quelques %).

20. **Copy whisper** (« Copier le whisper ») : ouvre la fenêtre (Ctrl+D) sur un objet qui a des offres, clique sur la **loupe** si les offres ne sont pas déjà là, survole une offre d'un vendeur en ligne, puis clique sur la pastille. Regarde la fenêtre pendant 2 secondes. Clique ensuite dans le jeu (la fenêtre et son voile se ferment), ouvre le chat (Entrée), colle (Ctrl+V), puis efface sans envoyer ; colle aussi dans le Bloc-notes.
    ✅ La pastille devient « ✓ Copied » (« ✓ Copié ») pendant 2 secondes, et la fenêtre par-dessus le jeu reste ouverte sur le même objet. Le texte collé est le message au vendeur (`@vendeur …`), dans le chat comme dans le Bloc-notes : ni vide, ni l'ancien contenu du presse-papiers.

21. **Ctrl+D après un whisper** : après le test 20, **Ctrl+D** sur le même objet. Puis refais la copie du whisper, ferme la fenêtre (un clic dans le jeu), **Ctrl+D** sur une case vide, et colle dans le chat (efface sans envoyer).
    ✅ Sur le même objet, la fenêtre se rouvre, ses filtres conservés. Sur la case vide, rien ne s'ouvre, et le collage donne toujours le whisper.

22. **Le whisper d'une devise** : **Ctrl+D** sur une devise de l'échange (une Orbe, par exemple), cherche ses offres, copie le whisper d'une offre d'un vendeur en ligne, puis colle dans le chat (efface sans envoyer).
    ✅ Le texte collé ne contient ni `{0}` ni `{1}`, et ses montants sont ceux de l'offre.

23. **Écran tactile** (facultatif, seulement sur un écran tactile, comme un ROG Ally) : ouvre la fenêtre (Ctrl+D) sur un objet rare, puis **un seul tap** du doigt dans le jeu, hors de la fenêtre. Rouvre-la sur le même objet, et fais **un appui long** (une seconde) hors de la fenêtre. Rouvre-la encore, fais un tap **dans** la fenêtre, sur la pastille des stats (**« Show N stats »** ou **« Hide stats »**), puis tout de suite un tap dans le jeu, hors de la fenêtre.
    ✅ Le tap simple et l'appui long ferment la fenêtre chacun du premier coup ; le tap dans la fenêtre plie ou déplie les stats et l'épingle (le voile s'affiche) ; le tap dans le jeu qui le suit ferme la fenêtre et le voile du premier coup. Note si ce dernier tap agit aussi dans le jeu (le personnage bouge, un objet est pris) : le voile retient le clic d'une souris, et un tap n'a jamais été essayé.

24. **Test libre** : joue quelques minutes en faisant des Ctrl+D comme d'habitude (plusieurs objets d'affilée, l'inventaire puis le coffre).
    ✅ Rien d'étrange : la fenêtre suit chaque objet, le jeu garde le clavier.

## Tes résultats

| Test | Résultat | Si ça cloche |
|---|---|---|
| 1. Inventaire |  |  |
| 2. Coffre |  |  |
| 3. Ctrl relâché vite |  |  |
| 4. Clic dans la fenêtre |  |  |
| 5. Case à cocher |  |  |
| 6. Clic dans le jeu |  |  |
| 7. Même objet |  |  |
| 8. Case vide |  |  |
| 9. Historique du presse-papiers |  |  |
| 10. Fenêtre principale réduite |  |  |
| 11. Barre des tâches |  |  |
| 12. Ctrl+C ferme la fenêtre |  |  |
| 13. Voir sur l'échange |  |  |
| 14. Alt+Tab |  |  |
| 15. Le jeu reste dessous |  |  |
| 16. Deux écrans (si possible) |  |  |
| 17. Jeu en administrateur (facultatif) |  |  |
| 18. Gestionnaire de presse-papiers (facultatif) |  |  |
| 19. Processeur |  |  |
| 20. Copy whisper |  |  |
| 21. Ctrl+D après un whisper |  |  |
| 22. Le whisper d'une devise |  |  |
| 23. Écran tactile (facultatif) |  |  |
| 24. Test libre |  |  |

Joins le fichier `exile-market.log` à ta réponse.
