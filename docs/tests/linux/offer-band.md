# La bande du tooltip d'une offre : les tests (22s3b)

## Pourquoi

Le bas du tooltip d'une offre est maintenant une bande jusqu'aux bords, en deux moitiés. Une offre d'achat immédiat montre « Instant buyout » et l'or à payer, un éclair discret derrière, puis **Check on trade** sur blanc, sans **Copy whisper**. Une offre en personne montre le statut du vendeur au-dessus de la bande, puis **Check on trade** et **Copy whisper**, sur blanc si le vendeur est en ligne, en gris s'il est absent. **Check on trade** d'un tooltip ouvre maintenant le site d'échange sur ce seul vendeur. Fais les tests d'affilée, sans m'attendre. Un ✅ suffit quand ça marche ; détaille seulement ce qui cloche. Puis dis-moi « fait ».

## Avant

1. Ferme Exile Market et Exiled Exchange 2.
2. Dans **Settings**, onglet **Search**, garde **Sellers** sur **Instant buyout and in person** (le choix par défaut).
3. Lance, dans Konsole (pas dans le terminal de VS Code : son bac à sable Flatpak n'a pas X11, la fenêtre ne s'ouvre pas) :

   ```
   cargo run --release
   ```

   dans le dossier du projet, sur la branche à tester.

4. Lance le jeu, avec dans l'inventaire un unique courant, vendu à la fois en achat immédiat et en personne (une ceinture, un anneau).

## Les tests

1. **La bande des deux sortes d'offres** : **Ctrl+D** sur l'unique, cherche ses offres, puis survole une ligne avec l'**éclair cyan**.
   ✅ En bas du tooltip, une bande jusqu'aux bords : à gauche, sur un gris plus sombre, « Instant buyout » et dessous, tout petit, l'or (« 15.1K gold »), un grand éclair très pâle derrière le mot « buyout » ; à droite, **Check on trade** sur blanc. Pas de **Copy whisper**.
   Survole **Check on trade**.
   ✅ Son texte grossit un peu, avec un léger rebond, et l'éclair s'éclaire.
   Clique dessus.
   ✅ Le navigateur ouvre le site d'échange, le filtre « Seller Account » rempli avec le compte du vendeur, et cette offre seule (ou quelques offres du même vendeur), avec son bouton d'achat.
   Reviens à Exile Market et survole une ligne avec un **point vert ou jaune**.
   ✅ Au-dessus de la bande, le point et « Online » ou « Away » ; à gauche, **Check on trade** sur le gris sombre ; à droite, **Copy whisper** sur blanc si le vendeur est en ligne, sur un gris plus clair s'il est absent.
   Clique sur **Copy whisper**.
   ✅ « Copied » et une coche pendant 2 secondes ; colle dans le chat du jeu sans l'envoyer : le whisper du vendeur (« @… Hi, I would like to buy your… »).
   Clique sur **Check on trade** de ce tooltip.
   ✅ Le site d'échange s'ouvre sur ce seul vendeur, comme plus haut.
   Dans **Settings**, onglet **Search**, passe **Sellers** sur **In person**, sans relancer la recherche, puis clique sur **Check on trade** du tooltip d'une offre à l'**éclair**.
   ✅ Le site d'échange montre encore l'offre de ce vendeur : le lien garde la recherche qui l'a trouvée. Remets **Sellers** sur **Instant buyout and in person**.

2. **Test libre** : d'autres items, l'interface en français (« Achat immédiat », « 1.6K or », « Voir sur l'échange »), la fenêtre par-dessus le jeu, un tooltip épinglé par un clic.
   ✅ Rien d'étrange : note tout ce qui te surprend.

## Résultats

| Test | Résultat | Remarque |
|---|---|---|
| 1. La bande des deux sortes d'offres | | |
| 2. Test libre | | |
