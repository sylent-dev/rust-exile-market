# Fenêtre par-dessus le jeu : les tests

Fais les tests 1 à 17 sur ton installation habituelle, puis les tests 18 à 30 sur un seul écran. Fais-les d'affilée, sans m'attendre. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche. Puis dis-moi « fait ».

Depuis l'étape 20c, la fenêtre se ferme toute seule quand le curseur s'éloigne de l'objet ou sort d'elle ; un clic dedans l'**épingle**, et un voile assombrit alors le jeu jusqu'à ce qu'elle se ferme (guides [overlay-moving-away](overlay-moving-away.md) et [overlay-veil](overlay-veil.md)).

L'Alt+Tab et le clic sur le voile, sur un seul écran, sont dans [overlay-game-left](overlay-game-left.md) (test 6) et [overlay-veil](overlay-veil.md) (test 4).

## Avant

1. Ferme Exile Market et Exiled Exchange 2.
2. Lance, dans Konsole (pas dans le terminal de VS Code : son bac à sable Flatpak n'a pas X11, la fenêtre ne s'ouvre pas) :

   ```
   cargo run --release
   ```

   dans le dossier de la branche à tester (le dossier du projet, ou le worktree donné avec la PR).

3. Lance le jeu en **plein écran fenêtré**, dans ton repaire.

4. Dans les réglages (l'engrenage), onglet **General** (« Général »), sous **Hotkey** (« Raccourci »), laisse **Close when the cursor moves away** (« Fermer quand le curseur s'éloigne ») coché.

## Les tests

1. **Inventaire** : ouvre l'inventaire, **Ctrl+D** sur un objet.
   ✅ Une fenêtre s'ouvre **juste à gauche de l'inventaire** (ni par-dessus, ni avec un trou), son haut à la hauteur du curseur.

2. **Coffre** : ouvre le coffre, **Ctrl+D** sur un objet.
   ✅ La fenêtre passe **juste à droite du coffre**.

3. **Clic dans la fenêtre** : sur un objet rare, clique sur **« Show N stats »** dans la fenêtre, puis appuie deux fois sur `I`.
   ✅ Les stats se déplient, la fenêtre grandit et reste ouverte (le clic l'épingle : le jeu s'assombrit un peu), le personnage ne bouge pas, et `I` ferme puis rouvre l'inventaire.

4. **Clic dans le jeu** : la fenêtre encore épinglée par le test 3, clique une fois dans le jeu, hors d'elle.
   ✅ La fenêtre et le voile se ferment, et le personnage ne bouge pas : le clic n'atteint pas le jeu.

5. **Même objet** : refais **Ctrl+D** sur l'objet du test 3.
   ✅ La fenêtre se rouvre, ses stats toujours dépliées, sans le voile.

6. **Case vide** : éloigne le curseur de l'objet et de la fenêtre, qui se ferme, puis **Ctrl+D** sur une case vide.
   ✅ Rien ne s'ouvre.

7. **Ctrl+C après la case vide** : après le test 6, attends **au moins une seconde**, puis fais **Ctrl+C** (pas D) sur l'objet du test 3, et regarde la fenêtre principale.
   ✅ Ses stats sont toujours dépliées et ses filtres inchangés : rien n'a bougé.

8. **Klipper** : ouvre l'historique du presse-papiers de KDE (l'icône du presse-papiers dans la barre des tâches).
   ✅ Le texte « Exile Market: copying an item from the game » n'y apparaît pas.

9. **Fenêtre principale réduite** : réduis la fenêtre principale d'Exile Market (son bouton –), retourne dans le jeu, **Ctrl+D** sur un objet, puis éloigne le curseur.
   ✅ La fenêtre par-dessus le jeu s'ouvre quand même (un peu plus lentement, c'est normal), puis se ferme quand le curseur s'éloigne. L'application ne plante pas.

10. **Processeur** : dans un terminal, lance `top -p $(pgrep -f target/release/exile-market)`. Dans le jeu, ouvre la fenêtre (Ctrl+D) et laisse-la ouverte une dizaine de secondes sans bouger la souris, puis regarde la colonne `%CPU`.
   ✅ Elle reste basse (quelques %), qu'Exile Market soit réduit ou non.

11. **Vingt Ctrl+D d'affilée** (facultatif) : enchaîne une vingtaine de Ctrl+D rapides sur des objets différents, puis sur le même.
   ✅ La fenêtre suit chaque objet (elle peut se fermer en chemin, puis se rouvrir sur lui), sans rester bloquée ni montrer l'objet d'avant.

12. **Ctrl+C ferme la fenêtre** : ouvre la fenêtre avec Ctrl+D sur un objet, puis fais **Ctrl+C** (pas D) sur l'objet de la case voisine, sans aller plus loin : la fenêtre se fermerait d'elle-même.
   ✅ La fenêtre par-dessus le jeu se ferme, et le nouvel objet s'affiche dans la fenêtre principale.

13. **Copy whisper** (« Copier le whisper ») : ouvre la fenêtre (Ctrl+D) sur un objet qui a des offres, clique sur la **loupe** si les offres ne sont pas déjà là, survole une offre d'un vendeur en ligne, puis clique sur la pastille. Regarde la fenêtre pendant 2 secondes. Clique ensuite dans le jeu, ouvre le chat (Entrée), colle (Ctrl+V), puis efface sans envoyer ; colle aussi dans un éditeur de texte (Kate).
   ✅ La pastille devient « ✓ Copied » (« ✓ Copié ») pendant 2 secondes, et la fenêtre par-dessus le jeu reste ouverte sur le même objet. Le texte collé est le message au vendeur (`@vendeur …`), dans le chat comme dans Kate : ni vide, ni l'ancien contenu du presse-papiers.

14. **Ctrl+D après un whisper** : après le test 13, **Ctrl+D** sur le même objet. Puis refais la copie du whisper, ferme la fenêtre (un clic dans le jeu), **Ctrl+D** sur une case vide, et colle dans le chat (efface sans envoyer).
   ✅ Sur le même objet, la fenêtre se rouvre, ses filtres conservés. Sur la case vide, rien ne s'ouvre, et le collage donne toujours le whisper.

15. **Le whisper d'une devise** : **Ctrl+D** sur une devise de l'échange (une Orbe, par exemple), cherche ses offres, copie le whisper d'une offre d'un vendeur en ligne, puis colle dans le chat (efface sans envoyer).
   ✅ Le texte collé ne contient ni `{0}` ni `{1}`, et ses montants sont ceux de l'offre.

16. **L'infobulle d'une orbe** (22f) : **Ctrl+D** sur un **Orbe divin**, puis survole l'icône de l'Orbe du chaos dans son titre, puis son montant, puis l'Orbe exalté sous « Vaut aussi ». Appuie ensuite sur `1`, sans avoir cliqué. Puis **Ctrl+D** sur un unique non identifié dont la base a plusieurs uniques, et survole le prix d'un unique possible, puis son nom s'il est coupé par « … ».
   ✅ Une infobulle donne le nom de l'orbe, puis en gris ce qu'elle vaut (« 1 = 70 Orbes exaltés », ou « 712 = 1 Orbe divin » sur l'Orbe exalté), dans la langue de l'interface. Le jeu garde le focus : `1` utilise la flasque, comme sans infobulle. Sur le prix d'un unique possible, la même infobulle, seule ; sur son nom coupé, le nom entier.

17. **Le battement de la loupe** (22n) : dans les réglages, décoche d'abord **Search the offers on the hotkey** (« Chercher les offres au raccourci ») : coché, la recherche part toute seule et la loupe ne bat pas (22aa, guide [hotkey-search](hotkey-search.md)). **Ctrl+D** sur une **arme ou une armure rare** jamais cherchée, et regarde la loupe du bloc des offres. Clique dessus, ferme la fenêtre (un clic dans le jeu), puis refais **Ctrl+D** sur le même objet. Enfin, **Ctrl+D** sur un unique, puis sur un **joyau rare** jamais cherché. Recoche le réglage à la fin.
   ✅ Sur l'arme ou l'armure, le bloc du prix dit « Prix estimé », des tirets à la place des montants, puis « Cherchez les offres ci-dessous pour estimer son prix. » ; juste après l'ouverture, un anneau blanc s'élargit deux fois autour de la loupe puis s'efface, sans gêner le jeu. Une fois cherchée, plus de battement à la réouverture. Sur l'unique, aucun battement. Sur le joyau, dont aucune stat n'est cochée au départ, la ligne dit « Cochez une statistique qui distingue cet objet pour l'estimer. », et la loupe ne bat pas.

## Sur un seul écran

Débranche ou désactive ton deuxième écran (ou fais ces tests sur une machine à un écran), jeu en **plein écran fenêtré**. Avant chaque test, bouge un peu la souris dans le jeu.

18. **La souris dans la fenêtre** : **Ctrl+D** sur un objet, puis passe la souris sur la fenêtre et sur ses offres, lis la barre d'état, et clique sur une case à cocher.
   ✅ Le curseur au-dessus de la fenêtre est la flèche du bureau, pas celui du jeu ; les offres s'éclairent au survol ; la case se coche. La barre d'état dit « Les touches vont ici · Échap ou s'éloigner : retour au jeu », puis, après le clic, « Les touches vont ici · Échap ou clic ailleurs : retour au jeu ». La barre des tâches reste cachée.

19. **Les touches du jeu** : la fenêtre encore épinglée par le test 18, appuie sur `1`, puis sur **Tab**, puis sur **Espace**, puis sur **Entrée**.
   ✅ La flasque ne part pas, et rien ne bouge dans la fenêtre : aucun bouton ni case n'est encadré, aucune case ne se coche, aucune recherche ne part, aucun chiffre ne s'écrit dans un champ.

20. **Ctrl+D sur un autre objet** : la fenêtre encore épinglée, **Ctrl+D** sur un autre objet, survole ses offres, puis reste 5 secondes sans bouger la souris, et survole-les de nouveau. Recommence deux fois, en cliquant d'abord dans la fenêtre pour l'épingler.
   ✅ La fenêtre se ferme puis se rouvre sur le nouvel objet ; après une seconde ou deux la souris y marche, et toujours après les 5 secondes. Dans le journal, aucune ligne « Another window became the active window » juste avant « Copy sent by the price-check hotkey ».

21. **Échap** : appuie sur **Échap**, puis sur `1`. Rouvre la fenêtre (Ctrl+D), clique dans un champ min, tape un nombre, puis appuie deux fois sur **Échap**.
   ✅ Le premier Échap ferme la fenêtre, et la flasque part ensuite. Dans le champ, le premier Échap quitte le champ (la fenêtre reste ouverte), le second la ferme.

22. **Clic dans la fenêtre principale** : coche **« Toujours au premier plan »** dans les réglages d'Exile Market, pour que sa fenêtre principale reste visible par-dessus le jeu (un Alt+Tab fermerait la fenêtre par-dessus le jeu avant le clic, 22ab2). **Ctrl+D** sur un objet et, sans cliquer dans la fenêtre par-dessus le jeu, va cliquer dans la fenêtre principale. Décoche ensuite le réglage.
   ✅ La fenêtre par-dessus le jeu se ferme en chemin, puis la fenêtre principale prend le clic et reste au premier plan : le jeu ne revient pas devant elle.

23. **Case vide** : **Ctrl+D** sur un objet qui a une case vide juste à côté, puis, la fenêtre ouverte, **Ctrl+D** sur cette case (plus loin, la fenêtre se ferme d'elle-même ; épinglée, elle se ferme aussi, guide [overlay-veil](overlay-veil.md)). Attends 3 secondes, puis survole les offres.
   ✅ La fenêtre reste sur le premier objet, et la souris y marche toujours après un instant. La barre d'état dit de nouveau « Les touches vont ici… ».
   Puis, toujours la fenêtre ouverte, **Ctrl+D** sur la même case vide et aussitôt **Alt+Tab** vers une autre fenêtre ; attends 3 secondes.
   ✅ La fenêtre par-dessus le jeu se ferme à l'Alt+Tab (22ab2), et l'autre fenêtre reste devant : le jeu ne revient pas par-dessus.

24. **Infobulle épinglée** : **Ctrl+D** sur un objet qui a des offres, clique sur une offre pour épingler son infobulle, puis appuie sur **Échap**, puis encore sur **Échap**.
   ✅ Le premier Échap ferme l'infobulle seulement ; le second ferme la fenêtre.

25. **Ctrl+D aussitôt revenu** : **Alt+Tab** vers une autre fenêtre, reviens au jeu, et fais aussitôt (moins d'une seconde) **Ctrl+D** sur un objet ; attends 2 secondes, puis survole la fenêtre.
   ✅ La souris marche dans la fenêtre, et la barre d'état dit « Les touches vont ici… ».

26. **Fenêtre principale réduite** : réduis la fenêtre principale d'Exile Market, puis **Ctrl+D** sur un objet, survole ses offres, et appuie sur **Échap**.
   ✅ La fenêtre s'ouvre, la souris y marche, Échap la ferme. L'application ne plante pas.

27. **Alt+F4** : **Ctrl+D** sur un objet, puis, la fenêtre ouverte et sans bouger la souris, appuie une seule fois sur **Alt+F4**. Puis appuie sur **Échap**, et regarde si la fenêtre principale d'Exile Market est toujours là (Alt+Tab).
   ✅ Alt+F4 ne ferme rien : ni le jeu, ni Exile Market. Échap ferme la fenêtre, et un nouveau Ctrl+D la rouvre. (Un second Alt+F4, une fois la fenêtre fermée, quitterait le jeu.)

28. **L'application tuée la fenêtre ouverte** : dans un second onglet de Konsole, lance `sleep 8; pkill -x exile-market`, retourne aussitôt dans le jeu, fais **Ctrl+D** sur un objet, attends sans bouger la souris que l'application s'arrête (8 secondes), puis appuie sur `1`. Ce test regarde ce que fait le bureau quand l'application disparaît sans se fermer : son résultat dépend de KWin, pas d'Exile Market.
   ✅ Le jeu reste au premier plan (pas de barre des tâches), et la flasque part, au besoin après un clic dans le jeu.

29. **Ctrl+D frappé vite** (revue de qualité du 2026-11-10) : dix fois de suite, sur des objets différents, frappe **Ctrl+D** en relâchant les deux touches aussitôt ; puis cinq fois en gardant **Ctrl** enfoncé une seconde après le D. Regarde ensuite la première ligne du journal qui commence par « Window manager ».
   ✅ Chaque frappe copie l'objet et ouvre la fenêtre ; aucune touche du jeu ne part (pas de flasque, pas de panneau ouvert par C), aucune touche ne reste enfoncée ensuite. Le journal dit « Window manager: KWin ».

30. **Test libre** : utilise la fenêtre comme en jeu pendant quelques minutes, sur un seul écran.
   ✅ Rien d'étrange : pas de point noir à l'écran, pas de touche perdue, pas de clic qui traverse.

## Tes résultats

| Test | Résultat | Si ça cloche |
|---|---|---|
| 1. Inventaire |  |  |
| 2. Coffre |  |  |
| 3. Clic dans la fenêtre |  |  |
| 4. Clic dans le jeu |  |  |
| 5. Même objet |  |  |
| 6. Case vide |  |  |
| 7. Ctrl+C après la case vide |  |  |
| 8. Klipper |  |  |
| 9. Fenêtre principale réduite |  |  |
| 10. Processeur |  |  |
| 11. Vingt Ctrl+D (facultatif) |  |  |
| 12. Ctrl+C ferme la fenêtre |  |  |
| 13. Copy whisper |  |  |
| 14. Ctrl+D après un whisper |  |  |
| 15. Le whisper d'une devise |  |  |
| 16. L'infobulle d'une orbe |  |  |
| 17. Le battement de la loupe |  |  |
| 18. La souris dans la fenêtre |  |  |
| 19. Les touches du jeu |  |  |
| 20. Ctrl+D sur un autre objet |  |  |
| 21. Échap |  |  |
| 22. Clic dans la fenêtre principale |  |  |
| 23. Case vide |  |  |
| 24. Infobulle épinglée |  |  |
| 25. Ctrl+D aussitôt revenu |  |  |
| 26. Fenêtre principale réduite |  |  |
| 27. Alt+F4 |  |  |
| 28. L'application tuée la fenêtre ouverte |  |  |
| 29. Ctrl+D frappé vite |  |  |
| 30. Test libre |  |  |
