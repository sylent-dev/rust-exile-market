# Les onglets Historique et Marché (26d)

## Pourquoi

La fenêtre principale a maintenant deux onglets : **Historique**, les 50 derniers objets copiés, et **Marché**, les prix des monnaies par catégorie. Une monnaie s'y déplie sur place, avec ses jours et ses offres. Les tests automatiques vérifient les prix, l'ordre et les clics ; ici, on regarde ce que seule la vraie fenêtre montre, le mouvement et la première vraie recherche d'une monnaie sur le site d'échange. Fais les tests d'affilée, sans m'attendre. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche. Puis dis-moi « fait ».

Les textes cités sont ceux de l'interface en français.

## Avant

1. Ferme Exile Market et Exiled Exchange 2, qui partage les limites du site d'échange.
2. Lance, dans Konsole (pas dans le terminal de VS Code : son bac à sable Flatpak n'a pas X11, la fenêtre ne s'ouvre pas) :

   ```
   cargo run --release
   ```

   dans le dossier du projet, sur la branche à tester.

3. Garde un second terminal ouvert sur le journal :

   ```
   tail -f ~/.local/state/exile-market/exile-market.log
   ```

4. Lance le jeu, avec un objet rare et une pile de monnaie dans l'inventaire.

## Les tests

1. **Une catégorie s'ouvre** : dans l'onglet **Marché**, clique sur **Essences**, puis sur le titre d'une autre catégorie, puis encore sur ce titre pour la replier.
   ✅ Le titre cliqué glisse jusque sous la recherche, ses lignes montent l'une après l'autre, la catégorie quittée se replie ; le tout en une demi-seconde, sans saccade ni saut à la fin. Repliée, son titre revient à sa place dans la liste, au plus près de là où tu l'avais cliqué.
   Réduis la fenêtre à sa hauteur minimale, descends tout en bas et ouvre la dernière catégorie.
   ✅ Son titre monte aussi tout en haut, et y reste.

2. **Une monnaie se déplie** : ouvre **Monnaie**, puis clique sur une ligne au milieu de la fenêtre. Passe le pointeur sur ses barres, puis fais défiler la liste.
   ✅ La ligne reste sous le pointeur et ses barres montent. Sous les barres, la date et le prix suivent celle qui est survolée. En défilant, le titre de la catégorie puis celui de la monnaie restent en haut.

3. **Ses offres, la première vraie recherche** : dans **Populaire**, déplie l'**Orbe du chaos** et clique sur la loupe. Sans attendre la réponse, déplie l'**Orbe divin**, attends trois secondes, puis reviens à l'Orbe du chaos.
   ✅ Aucune offre sous l'Orbe divin ; sous l'Orbe du chaos, ses offres, « 10 sur … en ligne », la plupart en Orbes exaltés. Le journal dit `Trade site: … offers found (Chaos Orb from … exalted)`, et aucune offre n'est sous le nombre écrit après `from`.
   Clique sur le double chevron sous les offres.
   ✅ D'autres offres s'ajoutent dessous, dix au plus.
   Une fois le compte à rebours fini, cherche aussi les offres de l'**Orbe divin**.
   ✅ Le journal finit par `(Divine Orb from … chaos)`, et les offres de l'Orbe du chaos sont toujours là quand tu la rouvres.

4. **Une copie ramène l'historique** : reste sur l'onglet **Marché** et fais **Ctrl+D** sur l'objet rare dans le jeu, puis sur la pile de monnaie.
   ✅ La fenêtre principale passe sur **Historique**, le dernier objet copié en premier et déplié. Un clic sur l'autre ligne le déplie à sa place dans la liste.
   Clique sur **Vider l'historique**, puis sur **Annuler**.
   ✅ Les deux objets reviennent.
   Retourne sur l'onglet **Marché** et clique sur le bug de la barre de titre.
   ✅ La case « Joindre l'objet : … » n'est pas cochée.

5. **L'historique revient au lancement** : reste sur l'onglet **Historique**. Fais **Ctrl+D** sur la pile de monnaie, puis sur l'objet rare, et attends son estimation. Change le minimum d'une de ses lignes, puis ferme Exile Market et relance-le.
   ✅ En haut de la liste, « Copiez un objet en jeu » et les touches `Ctrl` + `D` ; dessous, les deux objets, repliés, avec le prix et l'âge de leur copie. Déplié, l'objet rare a gardé ton minimum, et ses offres disent « Cherché il y a … Relancez pour voir ses offres. »
   Copie un objet : l'invitation disparaît, il s'ouvre à sa place. Clique sur **Vider l'historique**, puis ferme et relance encore, sans rien copier.
   ✅ L'historique est resté vide, sans **Annuler**.
   Clique sur le bug de la barre de titre.
   ✅ Aucune case « Joindre l'objet » : rien n'a été copié depuis le lancement.

6. **Test libre** : la recherche du marché, l'interface en anglais, une fenêtre étroite, une gemme de lignée, tes propres scénarios.
   ✅ Rien d'étrange : note tout ce qui te surprend.

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. Une catégorie s'ouvre | | |
| 2. Une monnaie se déplie | | |
| 3. Ses offres, la première vraie recherche | | |
| 4. Une copie ramène l'historique | | |
| 5. L'historique revient au lancement | | |
| 6. Test libre | | |
