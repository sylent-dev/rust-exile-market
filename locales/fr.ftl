# Textes de l'interface en français.
# Chaque message doit aussi exister dans en.ftl, la langue de référence.

## Barre de titre

# Le mode de la ligue, donné seulement par la couleur de son bloc et dans son infobulle.
league-mode-softcore = Softcore
league-mode-hardcore = Hardcore
# Infobulle du bloc de la ligue : son mode, puis ce que fait un clic.
league-tooltip = { $mode } · Changer de ligue
# À la place de la ligue, avant que les ligues arrivent au premier lancement.
league-loading = Chargement…
# Bulle sous le bloc de la ligue, quand une nouvelle ligue a commencé : son nom, puis une pastille.
new-league = { $league } a commencé.
new-league-switch = Y aller
# Bulle sous le bloc de la ligue, quand une version plus récente de l'application est sortie : sa version,
# puis une pastille qui ouvre la page de la version.
update-available = { $app } { $version } disponible.
update-download = Télécharger
# Infobulle de l'emblème, qui ramène aux onglets.
home-tooltip = Accueil
settings-tooltip = Réglages
# Infobulle du bug, à gauche de l'engrenage, qui ouvre le rapport de bug.
bug-report-tooltip = Signaler un bug
minimize-tooltip = Réduire
close-tooltip = Fermer

## Barre d'état

status-bar = { $prices } · { $trade }
# Aucun prix de la ligue, et la base des prix est injoignable ou illisible.
status-prices-unavailable = poe2scout : pas encore de prix
# Pendant le premier téléchargement des prix d'une ligue.
status-prices-downloading = poe2scout : téléchargement des prix…
# L'âge des prix, par exemple « il y a 12m ».
status-prices = poe2scout { $age }
status-prices-offline = poe2scout { $age } (hors ligne)
# La base des prix répond quelque chose que l'application ne peut pas lire.
status-prices-unreadable = poe2scout { $age } (illisible)
status-trade-idle = GGG trade : pas encore de recherche
# L'âge de la dernière recherche du site d'échange, par exemple « il y a 2m ».
status-trade = GGG trade { $age }
# Pendant une longue attente avant la prochaine recherche, par exemple « 4m ».
status-trade-wait = GGG trade : prochaine recherche dans { $wait }
# Pendant que les réglages sont ouverts, après la version (et une plus récente, s'il y en a une) : l'auteur.
status-made-by = Créé par { $author }
# Réglages ouverts et une version plus récente sortie, après la version en cours : un lien vers sa page.
status-update = { $version } disponible
# Le lien vers la page des dons sur Ko-fi, en dernier dans la barre d'état pendant que les réglages sont ouverts, après l'auteur.
donation-link = Soutenir sur Ko-fi
# Dans la fenêtre par-dessus le jeu, pendant la saisie d'un champ min ou max : les touches n'atteignent plus le jeu.
status-keyboard = Les touches vont dans cette fenêtre · Entrée ou Échap : retour au jeu
# Dans la fenêtre par-dessus le jeu, tout le temps où elle est ouverte sur un seul écran, où elle devient la fenêtre active pour que le jeu lâche la souris : les touches n'atteignent plus le jeu.
status-keyboard-single-screen = Les touches vont ici · Échap ou clic ailleurs : retour au jeu
# À la place de la ligne ci-dessus tant que la fenêtre se ferme dès que le curseur s'éloigne, jusqu'à ce qu'un clic ou un tour de molette dedans l'épingle.
status-keyboard-single-screen-move-away = Les touches vont ici · Échap ou s'éloigner : retour au jeu

## Fenêtre avant le premier objet

# Suivi des touches « Ctrl + D » (« Ctrl + C » sous macOS, sans raccourci, ou quand le raccourci ne copie pas).
empty-copy = Copiez un objet en jeu avec
empty-price = Son prix s'affichera ici.
# En texte pâle sous l'invitation : le jeu ne doit pas être en plein écran exclusif.
empty-display-mode = Jouez en plein écran fenêtré : en plein écran, le jeu ne laisse aucune application copier l'objet ni afficher son prix par-dessus.
# Quand la touche du raccourci est prise par une autre application. $hotkey ses touches (Ctrl+D), en gras dans les réglages.
hotkey-taken = { $hotkey } est déjà pris par une autre application.
# La même dans la bande des avertissements, sous la barre de titre.
hotkey-taken-warning = { hotkey-taken } Choisissez une autre touche dans les réglages.

## Objet copié illisible

item-unreadable = Cet objet n'a pas pu être lu.
item-unreadable-hint = Copiez-le de nouveau, ou copiez un autre objet.

## Téléchargement des prix

# À la place de l'invitation à copier un objet, tant qu'aucun prix de la ligue n'est connu.
download-title = Téléchargement des prix de { $league }
# Sous la barre, une tirée au hasard à chaque téléchargement.
download-quote-1 = On compte les Orbes exaltés un par un…
download-quote-2 = On négocie avec les marchands de Wraeclast…
download-quote-3 = On astique les Orbes divins…
download-quote-4 = On vérifie qu'aucun Miroir n'est vendu 1 Orbe du chaos…
download-quote-5 = On ignore les messages « still available? »…
download-quote-6 = On range les onglets du coffre. Encore…
download-quote-7 = Orbes du chaos en Orbes exaltés : le compte est bon…
download-quote-8 = On cherche le vendeur parti AFK dans son repaire…
download-quote-9 = Une requête par seconde : poe2scout mérite du respect…
download-quote-10 = On repère les offres appâts…

## Âges, arrondis à leur plus grande unité

age-now = à l'instant
age-minutes = il y a { $minutes }m
age-hours = il y a { $hours }h
age-days = il y a { $days }j
# La même chose dans la colonne étroite de l'historique des objets.
short-age-now = <1m
short-age-minutes = { $minutes }m
short-age-hours = { $hours }h
short-age-days = { $days }j

## Attentes, arrondies vers le haut

# Par exemple « 8s », « 4m ».
wait-seconds = { $seconds }s
wait-minutes = { $minutes }m
# L'unité du compte à rebours du bloc d'attente, dessinée en capitales sous son nombre (« 8 » sur « SEC ») : trois
# lettres, les mêmes dans toutes les langues.
countdown-seconds = sec
countdown-minutes = min

## Avertissements

clipboard-unreadable = Le presse-papiers ne peut pas être lu.
# L'âge des prix, par exemple « il y a 3h ».
prices-unreachable = La base des prix est injoignable. Dernière mise à jour { $age }.
prices-unavailable = Prix indisponibles, nouvelle tentative…
# La base des prix répond quelque chose que l'application ne peut pas lire : elle a peut-être changé.
prices-unreadable = La réponse de la base des prix est illisible. Dernière mise à jour { $age }.
prices-unreadable-retrying = Prix illisibles, nouvelle tentative…

## Bloc objet

# Ouvre la recherche de l'objet sur le site d'échange, dans le navigateur.
check-on-trade = Voir sur l'échange
# Les tags après la classe de l'objet, courts, proches des mots du client du jeu.
tag-corrupted = Corrompu
tag-twice-corrupted = Double corruption
tag-sanctified = Sanctifié
tag-fractured = Fissuré
tag-mirrored = Reflété
tag-unidentified = Non identifié
# L'infobulle d'un tag d'état, un filtre de la recherche : gris, les offres avec ou sans cet état ;
# allumé par un clic, les offres de cet état seulement. Double corruption gris dit « Corrompues ou non ».
state-corrupted-or-not = Corrompues ou non
state-corrupted-only = Offres corrompues seulement
state-twice-corrupted-only = Offres doublement corrompues seulement
state-sanctified-or-not = Sanctifiées ou non
state-sanctified-only = Offres sanctifiées seulement
state-fractured-or-not = Fissurées ou non
state-fractured-only = Offres fissurées seulement
state-mirrored-or-not = Reflétées ou non
state-mirrored-only = Offres reflétées seulement
tag-quality = Q { $value }%
tag-sockets = { $value ->
    [one] { $value } châsse
   *[other] { $value } châsses
}
tag-item-level = niv. { $value }
tag-stack = Pile { $size }/{ $max }
# Le niveau d'une gemme, après sa classe d'objet sous son nom : « Gemmes d'aptitude · Niveau 2 » ; une espace insécable garde le mot avec son nombre.
gem-level = Niveau { $value }
# Les valeurs principales de la base, chacune suivie de son nombre en gras : le DPS d'une arme,
# les défenses d'une armure ou d'un bouclier.
dps-physical = DPS physique
dps-elemental = DPS élémentaire
dps-chaos = DPS de chaos
# L'infobulle de chaque DPS : la valeur du jeu, pas le DPS de la base.
dps-tooltip = Avec sa qualité, ses modificateurs et ses runes
defence-armour = Armure
defence-evasion = Évasion
defence-energy-shield = Bouclier d'énergie
defence-block = Blocage
defence-runic-ward = Sauvegarde runique
# Les propriétés d'une pierre de téléportation, comme le jeu les nomme, chacune suivie de sa valeur en gras ;
# les noms -full, dans l'infobulle d'un nom raccourci, sont ceux du jeu.
waystone-revives = Résurrections
waystone-revives-full = Résurrections disponibles
waystone-item-rarity = Rareté des objets
waystone-pack-size = Taille des Groupes
waystone-monster-rarity = Rareté des Monstres
waystone-monster-effectiveness = Efficacité des Monstres
waystone-drop-chance = Pierres trouvées
waystone-drop-chance-full = Chances de trouver des Pierres de téléportation
# Le résumé d'un objet qui octroie des aptitudes, par exemple « Niveau 18 Sceau de puissance », jointes par « · ».
granted-skill = Octroie l'aptitude : { $skill }
# La ligne des prérequis, ses parties jointes par « · » : « Requiert niveau 65 · 145 Dex ».
requires = Requiert { $parts }
requirement-level = niveau { $value }
requirement-strength = { $value } For
requirement-dexterity = { $value } Dex
requirement-intelligence = { $value } Int

## Stats de l'objet

# La pilule sous le bloc objet, et une fois dépliée.
show-stats = { $count ->
    [one] Afficher { $count } stat
   *[other] Afficher { $count } stats
}
hide-stats = Masquer les stats
# Les petits titres des stats.
group-enchant = Enchantement
group-runes = Runes
group-implicit = Implicite
group-prefixes = Préfixes
group-suffixes = Suffixes
group-explicit = Explicite
# Les modificateurs d'un unique, sans préfixe ni suffixe.
group-unique = Unique
# Les filtres du type de base, de la rareté, du niveau d'objet, des châsses, de la qualité, du niveau requis et des modificateurs non révélés d'un objet rare, magique ou normal.
group-item = Objet
group-weapon = Arme
# L'armure, l'évasion, le bouclier d'énergie, le blocage et la sauvegarde runique d'une pièce d'armure ou d'un bouclier.
group-defences = Défenses
# Après le titre d'un groupe dont les nombres ne sont pas ceux que l'objet affiche : le site d'échange les compare à la qualité habituelle, que l'objet n'a pas atteinte ; puis l'infobulle de ces mots.
group-compared-quality = à { $quality }% de qualité
group-compared-quality-tooltip = Le site d'échange compare chaque offre à { $quality }% de qualité, ou à la sienne si elle est plus haute.
group-waystone = Pierre de téléportation
# Les filtres du niveau, de la qualité et des châsses d'une gemme d'aptitude.
group-gem = Gemme
# Les totaux que le site d'échange additionne sur plusieurs modificateurs.
group-pseudo = Pseudo
# À côté de Préfixes et Suffixes : combien l'objet en a, sur le maximum possible.
affix-fill = { $filled } sur { $max }
# Après lui, les places qu'il reste à l'objet pour un préfixe, ou pour un suffixe : « 2 sur 3 · 1 libre ». Sur un objet qui peut encore être fabriqué, une étiquette, un filtre de la recherche : éteinte au départ, allumée par un clic, les offres avec au moins autant de places libres.
open-places = { $open ->
    [one] { $open } libre
   *[other] { $open } libres
}
# De même tant qu'un modificateur de l'objet n'a pas d'affixe connu (une ligne en doute, un préfixe ou un suffixe) : il prend une place que le compte ne montre pas, donc les places libres sont un maximum.
open-places-up-to = jusqu'à { $open ->
    [one] { $open } libre
   *[other] { $open } libres
}
# L'étiquette de moins de places libres que l'objet n'en a, à côté de celle du dessus une fois allumée : « 1 ou plus » à côté de « 2 libres ».
open-places-or-more = { $least } ou plus
# L'infobulle de ces étiquettes : filtre éteint, les offres avec ou sans place libre ; allumé, ce que chaque étiquette recherche.
open-prefix-or-not = Avec un préfixe libre ou non
open-suffix-or-not = Avec un suffixe libre ou non
open-prefixes-or-more = { $least ->
    [one] { $least } préfixe libre ou plus
   *[other] { $least } préfixes libres ou plus
}
open-suffixes-or-more = { $least ->
    [one] { $least } suffixe libre ou plus
   *[other] { $least } suffixes libres ou plus
}
# La pilule d'un objet sans modificateurs, qui n'a que des filtres, et une fois dépliée.
show-filters = Afficher les filtres
hide-filters = Masquer les filtres
# À côté de la pilule : les filtres cochés pour la recherche.
active-filters = { $count ->
    [one] { $count } filtre
   *[other] { $count } filtres
}
# Une pilule à droite de la ligne de la pilule des stats, une fois dépliée, affichée tant qu'une stat est cochée : décoche toutes les stats, sans toucher à ce qu'est l'objet ; puis l'infobulle, et celle d'une pierre de téléportation.
uncheck-all = Tout décocher
uncheck-all-tooltip = Décoche toutes les stats : modificateurs, totaux, DPS et défenses. La base et la rareté restent.
uncheck-all-waystone-tooltip = Décoche toutes les stats : propriétés et modificateurs. Le palier et la rareté restent.
# Une pilule à sa gauche, ou seule à sa place, affichée dès qu'un filtre a changé : ramène tous les filtres à ceux du départ de l'objet, et son infobulle.
reset-filters = Rétablir
reset-filters-tooltip = Revient aux filtres de départ de cet objet, ses nombres aussi.
# À droite du premier petit titre, au-dessus des champs des filtres.
filter-range = min – max
# La première ligne de l'infobulle du champ d'un filtre qui part d'une part de la valeur de l'objet (le réglage Les filtres partent de) : la part, puis la valeur ; « 110 % de 18 » pour une ligne où une valeur basse est meilleure.
filter-share = { $share } % de { $value }
# La même ligne quand les filtres partent des valeurs de l'objet elles-mêmes.
filter-exact-value = La valeur de l'objet
# L'infobulle du champ d'un filtre : les jets qu'il accepte, puis, en gris, pour une ligne où une valeur basse est meilleure.
filter-rolls = Jets de { $low } à { $high }
filter-lower-better = Plus c'est bas, mieux c'est
# Les filtres des propriétés d'un objet, avec leur valeur.
filter-base-type = Base : { $base }
# Sous le type de base décoché : la classe de l'objet copié, cherchée à sa place.
filter-item-class = Classe cherchée : { $class }
# Le filtre de la rareté d'un objet normal, magique ou rare, avant le nom de sa rareté, dessiné dans sa couleur.
filter-rarity = Rareté :
# Le nom d'une rareté, comme le jeu l'écrit après « Rareté: ».
rarity = { $rarity ->
        [normal] Normal
        [magic] Magique
        [rare] Rare
        [unique] Unique
        [currency] Objet monétaire
       *[gem] Gemme
    }
filter-item-level = Niveau de l'objet : { $value }
filter-sockets = Châsses : { $value }
# Le niveau d'une gemme.
filter-gem-level = Niveau : { $value }
filter-quality = Qualité : { $value }%
# La qualité d'un catalyseur sur une bague, une amulette ou un joyau, courte avec son type ; un type que l'application ne connaît pas garde les mots du jeu ($words).
filter-catalyst-quality = { $kind ->
        [life] Qualité de vie
        [mana] Qualité de mana
        [defence] Qualité de défense
        [physical] Qualité physique
        [fire] Qualité de feu
        [cold] Qualité de froid
        [lightning] Qualité de foudre
        [chaos] Qualité de chaos
        [attack] Qualité d'attaque
        [caster] Qualité de sorts
        [speed] Qualité de vitesse
        [attribute] Qualité d'attributs
        [minion] Qualité de créatures
       *[other] Qualité ({ $words })
    } : { $value }%
filter-required-level = Niveau requis : { $value }
filter-physical-dps = DPS physique : { $value }
filter-elemental-dps = DPS élémentaire : { $value }
# Les filtres des défenses d'une pièce d'armure ou d'un bouclier, chacune à la qualité à laquelle le site d'échange la compare ; le blocage en pourcentage.
filter-armour = Armure : { $value }
filter-evasion = Évasion : { $value }
filter-energy-shield = Bouclier d'énergie : { $value }
filter-block = Blocage : { $value }%
filter-runic-ward = Sauvegarde runique : { $value }
# Les filtres du palier et des propriétés d'une pierre de téléportation ; $value a son signe pour un pourcentage (« +11 »).
filter-waystone-tier = Palier : { $value }
filter-waystone-revives = Résurrections disponibles : { $value }
filter-waystone-item-rarity = Rareté des objets : { $value }%
filter-waystone-pack-size = Taille des groupes : { $value }%
filter-waystone-monster-rarity = Rareté des monstres : { $value }%
filter-waystone-monster-effectiveness = Efficacité des monstres : { $value }%
filter-waystone-drop-chance = Chances de trouver des pierres de téléportation : { $value }%
# Les filtres des totaux pseudo, avec leur valeur.
pseudo-elemental-resistance = +{ $value }% aux Résistances Élémentaires au total
pseudo-chaos-resistance = +{ $value }% à la Résistance au chaos au total
pseudo-life = +{ $value } de Vie maximale au total
pseudo-mana = +{ $value } de Mana maximal au total
pseudo-strength = +{ $value } de Force au total
pseudo-dexterity = +{ $value } de Dextérité au total
pseudo-intelligence = +{ $value } d'Intelligence au total
pseudo-all-attributes = +{ $value } à tous les Attributs au total
pseudo-item-rarity = { $value }% de Rareté des Objets cédés au total
# Dans le groupe Objet : le nombre de modificateurs non révélés cherché.
pseudo-unrevealed-modifiers = Modificateurs non révélés : { $value }
# L'infobulle d'une ligne que le site d'échange ne peut pas chercher (un modificateur ajouté, reformulé ou retiré par un patch), sur deux lignes.
filter-unsearchable = Le site d'échange ne peut pas chercher cette ligne.
filter-unsearchable-hint = Il se peut que les offres ne l'aient pas.
# L'infobulle du filtre de la qualité d'un catalyseur : le site d'échange ne distingue pas les types.
filter-any-quality-kind = Le site d'échange cherche tout type de qualité : les offres d'un autre type ne comptent pas dans l'estimation.
# Après la plage du palier d'un modificateur : comment il a été ajouté à l'objet, dans sa couleur.
origin-desecrated = Profané
origin-fractured = Fissuré
origin-crafted = Artisanat
# Le modificateur vaal d'un unique corrompu : le mot du jeu, le même dans toutes les langues.
origin-vaal = Vaal
# À la place de l'origine : la devise qui a ajouté un modificateur dont le jeu n'écrit pas le palier.
origin-essence = Essence
origin-alloy = Alliage
# Un modificateur profané pas encore révélé, dans son groupe ; et la note sous les stats de son objet.
unrevealed-prefix = Préfixe profané non révélé
unrevealed-suffix = Suffixe profané non révélé
unrevealed-note = Un modificateur non révélé peut changer l'objet : ses autres stats partent décochées.
# Sous les stats d'un objet rare ou magique copié depuis l'échange du jeu, sans les affixes ni les paliers de la copie avancée.
trade-copy-note = Les paliers sont trouvés d'après les valeurs.
# Sa seconde phrase, sur une ligne à elle, dès qu'une ligne est en doute (« Palier incertain »).
uncertain-tier-note = Un palier est incertain quand plusieurs modificateurs correspondent à sa valeur.
# À la place du palier d'une ligne copiée depuis l'échange du jeu, petit et gris : plusieurs modificateurs correspondent à sa valeur et rien ne dit lequel a été tiré.
tier-uncertain = Palier incertain
# De même pour une valeur qu'aucun modificateur des données du jeu ne contient (un objet copié avant un patch), et son info-bulle.
tier-not-found = Aucun palier trouvé
tier-not-found-why = Aucun modificateur connu ne contient cette valeur.
# Sous les stats d'un objet sanctifié copié depuis l'échange du jeu, à la place de la note des paliers : la sanctification déplace chaque valeur, peut-être hors de son palier, donc aucun palier n'est cherché.
sanctified-note = Les valeurs d'un objet sanctifié peuvent sortir de leur palier : aucun n'est trouvé.
# Sous les stats d'un objet unique copié depuis l'échange du jeu, sans les plages de la copie avancée : ses jets viennent de la base de prix.
unique-rolls-note = Les jets sont ceux de poe2scout.
# Après la plage d'une ligne d'un joyau perdu dans le temps, sur un petit bloc gris : les talents du rayon qui reçoivent la ligne. La ligne est affichée sans les mots du jeu qui les nomment.
radius-small = Mineurs
radius-notable = Éminents
# Après la plage d'un palier trouvé d'après les valeurs, quand la ligne peut être un préfixe ou un suffixe : l'affixe de ce palier, en gris.
affix-prefix = Préfixe
affix-suffix = Suffixe
# La même chose pour un modificateur d'un seigneur de l'Abîme (Amanamu, Kurgal, Ulaman), d'un seul palier, pour que sa rangée sans numéro de palier se lise « le seul » : « Préfixe d'Amanamu ».
lord-prefix = { $lord ->
    [Kurgal] Préfixe de Kurgal
   *[other] Préfixe d'{ $lord }
}
lord-suffix = { $lord ->
    [Kurgal] Suffixe de Kurgal
   *[other] Suffixe d'{ $lord }
}
# L'infobulle de « Suffixe » sous une ligne qui additionne un préfixe et un suffixe de la même stat, le préfixe écrit au-dessus.
added-up-with-prefix = Additionné au préfixe sur cette ligne
# Après la plage de la part d'un hybride dans une ligne qui additionne deux modificateurs de la même stat, et sous ses autres lignes, en gris ; avec son affixe quand l'autre part est de l'autre affixe (un préfixe hybride additionné à un suffixe pur).
hybrid = Hybride
hybrid-prefix = Préfixe hybride
hybrid-suffix = Suffixe hybride
# L'infobulle de « Hybride » sur la ligne qui additionne la part d'un hybride : les autres lignes de l'hybride, p. ex. « Avec +195 au Score de Précision ».
hybrid-with = Avec { $lines }
# Deux autres lignes d'un hybride dans l'infobulle ci-dessus : « +38 à l'Armure et +35 au Score d'Évasion ».
hybrid-lines-and = { $first } et { $second }
# L'infobulle de « Hybride » sous les autres lignes de l'hybride : la plage de sa part sur la ligne qui l'additionne, puis cette ligne, p. ex. « Avec 75–79 des 258% d'Augmentation des Dégâts Physiques ».
hybrid-part = Avec { $ranges } des { $line }

## Bloc prix

price-label = Prix
# Le prix d'un objet rare, magique ou normal, d'après les offres d'objets similaires.
estimated-price-label = Prix estimé
# À droite du titre du prix.
offers = { $count ->
    [one] { $count } offre
   *[other] { $count } offres
}
# L'infobulle d'une orbe d'un prix, sous son nom : ce que vaut un Orbe divin ou un Orbe du chaos en Orbes
# exaltés, d'après les taux de la base de prix ($amount ; $count, le même nombre, pour le pluriel).
orb-rate-in-exalted = 1 = { $amount } { $count ->
    [one] Orbe exalté
   *[other] Orbes exaltés
}
# La même sous le nom de l'Orbe exalté : combien font un Orbe divin.
orb-rate-for-divine = { $amount } = 1 Orbe divin
# La variation d'abord, avec un vrai signe moins.
trend-rise = +{ $percent }% sur les { $days } derniers jours
trend-fall = −{ $percent }% sur les { $days } derniers jours
trend-stable = Stable sur les { $days } derniers jours
# Sous le titre du prix d'un unique fondé sur moins de 5 offres, en jaune.
low-reliability-offers = { $count ->
    [0] Fiabilité faible : aucune offre récente
    [one] Fiabilité faible : { $count } offre
   *[other] Fiabilité faible : { $count } offres
}
# Dans l'infobulle d'une monnaie au prix gris dans une liste : moins de 10 unités échangées dans la dernière heure.
low-reliability-exchanged = { $count ->
    [0] Fiabilité faible : aucun échangé en une heure
    [one] Fiabilité faible : { $count } échangé en une heure
   *[other] Fiabilité faible : { $count } échangés en une heure
}
# À droite du titre d'un prix estimé : les offres similaires trouvées.
similar = { $count ->
    [one] { $count } similaire
   *[other] { $count } similaires
}
# Sous le titre d'un prix estimé d'après moins de 5 offres, les offres suspectes mises à part.
low-reliability-similar = { $count ->
    [one] Fiabilité faible : { $count } offre similaire
   *[other] Fiabilité faible : { $count } offres similaires
}
# Sous un prix estimé : comment il est calculé, sans son point final (estimate-note).
estimate-median = { $count ->
    [one] Prix de la seule offre similaire
   *[other] Médiane des { $count } offres similaires
}
estimate-median-cheapest = Médiane des { $count } offres similaires les moins chères
# La même, quand la qualité d'un catalyseur est cherchée : les offres d'un autre type de qualité ($quality, quality-of-kind) ne comptent pas.
estimate-median-of = { $count ->
    [one] Prix de la seule offre similaire de { $quality }
   *[other] Médiane des { $count } offres similaires de { $quality }
}
estimate-median-cheapest-of = Médiane des { $count } offres similaires les moins chères de { $quality }
# La note d'une estimation ($note, l'une des quatre ci-dessus) ; avec la fourchette des offres comptées,
# de la moins chère à la plus chère, dans une seule devise ($currency : div ou ex) : « …, de 2 à 3 div. »
estimate-note = { $note }.
estimate-note-range = { $note }, de { $cheapest } à { $dearest } { $currency }.
# Le type de la qualité d'un catalyseur, dans une phrase.
quality-of-kind = { $kind ->
        [life] qualité de vie
        [mana] qualité de mana
        [defence] qualité de défense
        [physical] qualité physique
        [fire] qualité de feu
        [cold] qualité de froid
        [lightning] qualité de foudre
        [chaos] qualité de chaos
        [attack] qualité d'attaque
        [caster] qualité de sorts
        [speed] qualité de vitesse
        [attribute] qualité d'attributs
        [minion] qualité de créatures
       *[other] qualité
    }
# Un unique non identifié dont la base a plusieurs uniques.
identify-to-price = Identifiez l'objet pour obtenir son prix.
possible-uniques = Uniques possibles
# À la place du prix d'un unique possible sans offre.
no-offers = Aucune offre
# Sous les tirets du prix estimé d'un objet rare, magique ou normal, ou d'une gemme d'aptitude, avant sa
# recherche : quoi faire, le bloc des offres étant sous le bloc du prix.
search-to-estimate = Cherchez les offres ci-dessous pour estimer son prix.
# Un objet rare ou magique dont aucun filtre ne compare les statistiques : les offres de tout
# objet de sa base ne diraient rien de son prix.
check-to-estimate = Cochez une statistique qui distingue cet objet pour l'estimer.
# Après une recherche dont aucune offre n'est comptée, certaines payées dans une devise sans prix, ou cotée sur moins de 10 échanges.
no-offer-counted-to-estimate = Aucune offre similaire n'est payée dans une devise au prix fiable.
# Un objet à nom fixe dont le prix n'est pas encore connu, ou manquant.
prices-downloading = Les prix de { $league } sont en cours de téléchargement…
# Avant que la ligue soit connue, au premier lancement.
prices-downloading-no-league = Téléchargement des prix…
french-names-downloading = Les noms français des objets sont en cours de téléchargement…
no-price-found = Aucun prix trouvé pour cet objet dans { $league }.

## Onglets de la fenêtre principale

# Les derniers objets copiés, puis les prix des monnaies.
tab-item-history = Historique
tab-market = Marché

## Historique des objets

# Au-dessus de la liste des derniers objets copiés.
history-count = { $count ->
    [one] { $count } objet
   *[other] { $count } objets
}
# En tête de la liste, du lancement à la première copie, au-dessus de « empty-price », les touches « Ctrl + D » à droite des deux.
history-copy = Copiez un objet en jeu
# Au bout de la bande au-dessus de la liste, à droite : vide la liste, sans question.
history-clear = Vider l'historique
# Une fois la liste vidée, par-dessus l'invitation du premier lancement, puis son bouton, qui fait revenir les objets.
history-cleared = { $count ->
    [one] { $count } objet effacé.
   *[other] { $count } objets effacés.
}
history-undo = Annuler
# Sur la ligne d'un objet, à la place de son prix, en le moins de mots possible. Un unique non identifié, par le nombre
# d'uniques qu'il peut être :
possible-count = { $count } possibles
# Un objet au prix tiré de ses offres : pas encore cherché, sa recherche en cours, puis cherché sans offre à compter.
row-not-searched = Pas cherché
row-searching = Recherche…
row-no-estimate = Pas d'estimation
# Un unique ou une monnaie dont le prix n'est pas connu.
row-no-price-yet = Pas encore de prix

## Bloc offres

offers-label = Offres
# Avant la première recherche de l'objet, à côté du bloc de recherche.
offers-search-hint = Une recherche par clic, dans les limites du site d'échange.
# À la place de la ligne ci-dessus, tant que le raccourci laisse les recherches à un clic : la
# dernière requête envoyée au site d'échange a échoué ou a été refusée.
offers-left-to-click = La dernière recherche a échoué : cliquez pour chercher.
offers-search-tooltip = Chercher les offres
offers-searching = Recherche sur le site d'échange…
# Sous le titre, par exemple « recherche il y a 2m ».
offers-searched = recherche { $age }
# À sa place, à côté du bloc de recherche, quand seule l'estimation d'une recherche plus ancienne est gardée, pas ses offres,
# par exemple « il y a 1j ».
offers-forgotten = Cherché { $age }. Relancez pour voir ses offres.
# À droite du titre : les offres affichées, parmi celles trouvées.
offers-count = { $shown } sur { $total }
# La même chose, quand les vendeurs cherchés sont ceux en personne, tous en ligne ou absents.
offers-count-online = { $shown } sur { $total } en ligne
# Les titres des colonnes des offres.
offers-column-price = Prix
offers-column-per-unit = Par unité
offers-column-stack = Pile
offers-column-item-level = Niv.
offers-column-listed = Publiée
offers-again-tooltip = Chercher à nouveau
# L'infobulle du bloc sombre pendant qu'on attend la réponse de la dernière recherche ou
# des offres suivantes.
offers-busy-tooltip = En attente de la réponse du site d'échange
# L'infobulle du compte à rebours avant la prochaine recherche, par exemple « 8s ».
offers-next-search-tooltip = Prochaine recherche dans { $wait }
# Sous le titre, pendant une longue attente, par exemple « 4m ».
offers-limit = Limite du site atteinte : prochaine recherche dans { $wait }.
# Pendant l'attente d'un refus du site d'échange qui ne nomme pas de limite (HTTP 403), par exemple « 1m », puis
# quoi faire dessous, comme sous la recherche refusée d'une monnaie ; $report est offers-report.
offers-forbidden = Refus du site d'échange : prochaine recherche dans { $wait }.
offers-report-hint = Si cela se répète, { $report }.
offers-none = Aucune offre avec ces filtres.
# La même chose, quand les vendeurs cherchés sont ceux en personne, tous en ligne ou absents.
offers-none-online = Aucune offre en ligne avec ces filtres.
offers-none-hint = Décochez une stat ou baissez un minimum, puis cherchez à nouveau.
# Aucune offre d'une monnaie, qui n'a pas de filtre à changer, puis la même phrase quand ses vendeurs sont tous en ligne ou absents.
offers-none-of-item = Aucune offre pour cet objet.
offers-none-of-item-online = Aucune offre en ligne pour cet objet.
# La même chose, quand elle a été cherchée à partir de la moitié de son prix : des offres moins chères peuvent
# exister, des appâts le plus souvent.
offers-none-near-price = Aucune offre en ligne proche de son prix.
offers-unreachable = Le site d'échange est injoignable.
# Une recherche que le site d'échange a refusée avec une erreur (une stat renommée par un patch, le plus souvent),
# puis quoi faire en dessous ; $report est offers-report, un lien qui ouvre le signalement de bug.
offers-refused = Le site d'échange a refusé cette recherche.
offers-refused-hint = Décochez un filtre et cherchez à nouveau. Si cela se répète, { $report }.
offers-report = signalez-le
# Le site d'échange demande un compte, puis où voir les offres.
offers-account = Le site d'échange demande un compte.
offers-searches-without-account = Exile Market cherche sans compte.
offers-account-hint = { offers-searches-without-account } Voyez les offres dans votre navigateur, avec « { check-on-trade } ».
# Une réponse du site d'échange que l'application ne sait pas lire, puis quoi faire en dessous ; $report est offers-report-start.
offers-unreadable = La réponse du site d'échange est illisible.
offers-unreadable-hint = Le jeu a peut-être changé. { $report }, pour qu'Exile Market soit corrigé.
offers-report-start = Signalez-le
offers-identify = Identifiez l'objet pour chercher ses offres.
# Le double chevron sous la liste.
offers-more-tooltip = Afficher plus d'offres
# L'infobulle d'une offre : un prix très en dessous du marché, le statut du vendeur, et la
# pastille qui copie le message (whisper) du site d'échange.
offers-suspicious = Attention : très en dessous du prix du marché.
# Sous le nom d'une offre dont la qualité d'un catalyseur est d'un autre type que celle de l'objet, quand sa qualité est cherchée.
offers-other-quality = Qualité d'un autre type : cette offre ne compte pas dans l'estimation.
# Après le nom de la devise d'une offre que l'estimation ne compte pas, dans la liste : une devise sans prix, ou cotée sur moins de 10 échanges.
offer-not-counted = non comptée
# Après le prix d'une telle offre, dans la liste : son type de qualité, écrit comme le filtre, pour qu'il se lise comme une qualité et non comme un nom.
offer-quality-kind = { $kind ->
        [life] Qualité de vie
        [mana] Qualité de mana
        [defence] Qualité de défense
        [physical] Qualité physique
        [fire] Qualité de feu
        [cold] Qualité de froid
        [lightning] Qualité de foudre
        [chaos] Qualité de chaos
        [attack] Qualité d'attaque
        [caster] Qualité de sorts
        [speed] Qualité de vitesse
        [attribute] Qualité d'attributs
        [minion] Qualité de créatures
       *[other] Autre qualité
    }
seller-online = En ligne
seller-away = Absent
seller-offline = Hors ligne
instant-buyout = Achat immédiat
# L'or que l'acheteur paie en plus du prix, sous « Achat immédiat » dans l'infobulle d'une offre.
gold-fee = { $amount } or
copy-whisper = Copier le whisper
whisper-copied = Copié
# Le système a refusé le texte : un clic sur la pastille réessaie.
whisper-copy-failed = Non copié, réessayer

## Bloc d'une monnaie

# Sous le nom d'une pile, puis le prix d'une unité : « Pile de 7 · 5.24 ex l'unité ».
stack-of = Pile de { $size }
price-each = { $price } l'unité
# Au-dessus de son prix dans les autres orbes.
also-worth = Vaut aussi
# Au-dessus des unités échangées en une heure, ou le jour sous le pointeur.
units-exchanged = Échangés
# Un jour sous les barres, « 22 déc. » ; $month de 1 à 12.
date = { $day ->
    [1] 1er
   *[other] { $day }
} { $month ->
    [1] janv.
    [2] févr.
    [3] mars
    [4] avr.
    [5] mai
    [6] juin
    [7] juil.
    [8] août
    [9] sept.
    [10] oct.
    [11] nov.
   *[12] déc.
}
# Son prix : « 22 déc. : 509 div ».
price-on-date = { $date } : { $price }

## Marché

# Dans le champ de recherche vide, au-dessus de la liste des monnaies.
market-search = Chercher une monnaie ou une catégorie
# L'infobulle de la croix qui vide ce champ.
market-search-clear = Effacer
# À la place de la liste. $text est ce que le joueur a tapé.
no-currency-found = Aucune monnaie trouvée pour « { $text } »
# Le titre des orbes dans lesquels tous les prix sont donnés, au-dessus des catégories.
market-popular = Populaire
# Les catégories de la bourse aux monnaies du jeu.
category-currency = Monnaie
category-abyss = Abysse
category-atziris-temple = Temple d'Atziri
category-breach = Brèche
category-conquerors = Conquérants
category-delirium = Délire
category-essences = Essences
category-expedition = Expédition
category-fragments = Fragments
category-idols = Idoles
category-lineage-gems = Gemmes de lignée
category-ritual = Rituel
category-runes = Runes
category-soul-cores = Noyaux d'âme
category-uncut-gems = Gemmes brutes

## Réglages

# Le premier onglet des réglages : la langue, le jeu et le raccourci.
settings-general = Général
# Le second onglet : les offres cherchées et les filtres dont part un objet.
settings-search = Recherche
# Libellé au-dessus des choix de la langue.
settings-language = Langue
# La langue du système, quand l'interface l'a.
language-system = Système
# Chaque langue est nommée dans sa propre langue, pour qu'un joueur trouve la sienne dans n'importe quelle langue.
language-english = English
language-french = Français
settings-always-on-top = Toujours au premier plan
# La ligne sous Toujours au premier plan, ce qu'elle fait.
settings-always-on-top-help = Garde la fenêtre au-dessus du jeu.
# Libellé au-dessus de Toujours au premier plan et de Fermer avec le jeu.
settings-game = Jeu
settings-close-with-game = Fermer avec le jeu
# La ligne sous Fermer avec le jeu, ce qu'elle fait.
settings-close-with-game-help = Exile Market se ferme quand Path of Exile 2 se ferme.
# Libellé au-dessus de la recherche des offres au raccourci et des vendeurs, premier dans l'onglet Recherche.
settings-offers = Offres
# Le raccourci d'estimation du prix lance la première recherche d'un objet à estimer, ou laisse chaque recherche à un clic.
settings-search-on-hotkey = Chercher les offres au raccourci
# La ligne sous Chercher les offres au raccourci, ce qu'elle fait.
settings-search-on-hotkey-help = Au raccourci, un objet à estimer est cherché tout de suite, dans les limites du site d'échange.
# Titre au-dessus des trois choix des vendeurs dont les offres sont cherchées, sous la recherche au raccourci.
settings-sellers = Vendeurs
# Les offres à achat immédiat, achetées tout de suite sur le site d'échange même quand leur vendeur est hors ligne, et celles en personne d'un vendeur en ligne ou absent.
settings-sellers-both = Achat immédiat et en personne
settings-sellers-instant-buyout = Achat immédiat
# Les offres d'un vendeur en ligne ou absent, achetées par un whisper.
settings-sellers-in-person = En personne
# La ligne sous les choix des vendeurs.
settings-sellers-help = Une offre à achat immédiat est un vrai prix, même vendeur hors ligne.
# Libellé au-dessus des totaux pseudo, des paliers cochés et de la part dont partent les filtres, dans l'onglet Recherche.
settings-filters = Filtres
# Les totaux pseudo d'un objet rare ou magique affichés parmi ses filtres, ou ni affichés ni cherchés.
settings-pseudo-totals = Afficher les totaux pseudo
# La ligne sous Afficher les totaux pseudo, ce qu'elle fait.
settings-pseudo-totals-help = Résistances, vie, mana, attributs et rareté, additionnés.
# Titre au-dessus des quatre pilules des paliers des modificateurs d'un objet rare qui partent cochés, sous les totaux pseudo.
settings-checked-tiers = Cocher les modificateurs d'un objet rare
# La première pilule : aucun palier, tous les modificateurs d'un objet rare partent décochés.
settings-checked-tiers-none = Aucun
# Ce qu'un lecteur d'écran dit de la pilule des paliers 1 et 2, écrite « T1 », une flèche, « T2 ».
settings-checked-tiers-1-and-2 = T1 et T2
# La même chose pour la pilule des paliers 1 à 3, écrite « T1 », une flèche, « T3 ».
settings-checked-tiers-1-to-3 = T1 à T3
# Ce qu'un lecteur d'écran dit d'une pilule de ces paliers ; $tiers est la pilule en mots (« Aucun », « T1 », « T1 et T2 », « T1 à T3 »).
settings-checked-tiers-spoken = Cocher les modificateurs d'un objet rare : { $tiers }
# La ligne sous les pilules, sur Aucun.
settings-checked-tiers-none-help = Tous les modificateurs d'un objet rare partent décochés.
# La ligne sous les pilules, sur T1.
settings-checked-tiers-1-help = Les modificateurs de palier 1 d'un objet rare partent cochés.
# La ligne sous les pilules, sur les paliers 1 et 2.
settings-checked-tiers-1-and-2-help = Les modificateurs de paliers 1 et 2 d'un objet rare partent cochés.
# La ligne sous les pilules, sur les paliers 1 à 3.
settings-checked-tiers-1-to-3-help = Les modificateurs de paliers 1 à 3 d'un objet rare partent cochés.
# Titre au-dessus des sept pilules de la part des valeurs d'un objet dont partent ses filtres, sous les paliers cochés.
settings-filter-start = Les filtres partent de
# Une pilule de cette part, en pour cent.
settings-filter-start-share = { $share } %
# Ce qu'un lecteur d'écran dit d'une pilule de cette part.
settings-filter-start-spoken = Les filtres partent de { $share } %
# La ligne sous les pilules, sous 100 %.
settings-filter-start-help = Une part des valeurs de l'objet : des objets proches, pas seulement identiques. Plus bas, plus d'offres, moins bonnes en tête.
# La ligne sous les pilules, à 100 %.
settings-filter-start-exact-help = Les valeurs de l'objet : chaque offre le vaut au moins sur chaque filtre, mais on en trouve moins.
# Libellé au-dessus du raccourci d'estimation du prix.
settings-hotkey = Raccourci
# Le raccourci activé ou non, ses touches après lui, dans un bouton qui ouvre la liste des touches.
settings-hotkey-price-check = Estimer le prix en jeu
settings-hotkey-help = Copie l'objet sous le curseur et affiche son prix par-dessus le jeu.
# Sous le raccourci : la fenêtre par-dessus le jeu se ferme toute seule quand le curseur s'éloigne, ou reste jusqu'à un clic ailleurs.
settings-close-when-cursor-moves-away = Fermer quand le curseur s'éloigne
# La ligne sous Fermer quand le curseur s'éloigne, ce qu'elle fait.
settings-close-when-cursor-moves-away-help = La fenêtre par-dessus le jeu se ferme dès que le curseur s'éloigne ; un clic dedans la garde jusqu'à un clic ailleurs.
# L'infobulle du bouton des touches du raccourci.
settings-hotkey-change = Changer la touche
# À droite des touches par défaut, dans la liste des touches du raccourci.
settings-hotkey-default = Par défaut
# La touche du raccourci prise par une autre application, dans les réglages : « hotkey-taken » d'abord, puis cette phrase sur une ligne à elle. $copy les touches de la copie du jeu (Ctrl+C), en gras.
hotkey-taken-settings = Choisissez une autre touche, ou copiez avec { $copy }.
# Le nom de la touche Maj, dans les touches du raccourci (Ctrl+Maj+D), comme sur les claviers français et dans les textes de Windows.
key-shift = Maj
# Demandée par Grinding Gear Games pour les outils de la communauté.
disclaimer = Ce produit n'est ni affilié à Grinding Gear Games ni approuvé par ce studio, de quelque manière que ce soit.

## Rapport de bug

# L'aperçu du rapport de bug, à la place du contenu de la fenêtre. Le rapport lui-même est écrit en anglais, la
# langue des issues, quelle que soit la langue de l'interface.
bug-report-title = Signaler un bug
bug-report-intro = Le rapport s'ouvre sur GitHub avec le texte ci-dessous. Décrivez-y ce qui s'est passé, puis envoyez-le.
# Libellé au-dessus du résumé du rapport : la version, le système, les langues, la ligue et les réglages.
bug-report-sent = Envoyé avec le rapport
# Libellé au-dessus des dernières lignes du journal.
bug-report-log = Journal
# Sous les lignes du journal. « another window » reste en anglais : le rapport l'écrit ainsi.
bug-report-log-note = Ses dernières lignes. Les autres fenêtres sont écrites « another window ».
# Deux pastilles jointes à droite du libellé du journal, qui choisissent le journal envoyé : celui de cette session, ou
# de la session précédente, choisi d'office après un plantage.
bug-report-this-session = Cette session
bug-report-previous-session = La précédente
# Ce qu'un lecteur d'écran dit de l'une de ces pastilles, $session son mot.
bug-report-log-session = Journal : { $session }
# À la place des lignes du journal, quand il ne peut pas être lu.
bug-report-no-log = Le journal ne peut pas être lu.
# Case qui joint l'objet au rapport, $name son nom, en gras après les deux-points ; un nom long est coupé par « … ».
bug-report-join-item = Joindre l'objet : { $name }
# Case qui joint le texte d'un objet qui n'a pas pu être lu.
bug-report-join-unreadable = Joindre l'objet qui n'a pas pu être lu
# L'action principale : le formulaire de GitHub ouvert dans le navigateur, ses champs remplis.
bug-report-open = Ouvrir sur GitHub
# Copie tout le journal de la session choisie, à coller dans l'issue ; « Copié » après un clic, jusqu'à la fermeture de l'aperçu ou le choix de l'autre journal, pas encore copié.
bug-report-copy = Copier le journal
bug-report-copied = Copié
# Le système a refusé le journal : un clic sur la pastille réessaie.
bug-report-copy-failed = Non copié, réessayer
bug-report-account = Un compte GitHub est nécessaire.

## Fenêtre qui ne peut pas s'ouvrir

# Une boîte de dialogue du système quand la fenêtre de l'application ne peut pas s'ouvrir, ses paragraphes dans cet
# ordre : ce qui a échoué, que faire, le journal (autre cause seulement), puis l'erreur elle-même, en anglais. $app est
# le nom de l'application.
# Pas d'écran X11 (Linux) : ni X11 ni XWayland.
window-error-display = { $app } ne peut pas ouvrir sa fenêtre : il lui faut X11, ou XWayland sur un bureau Wayland.
window-error-display-fix = Installez XWayland (le paquet xwayland sur la plupart des distributions), puis relancez { $app }.
# Pas d'OpenGL 2.1, le minimum avec lequel l'application dessine.
window-error-opengl = { $app } ne peut pas ouvrir sa fenêtre : il lui faut OpenGL 2.1 ou plus récent, que le pilote graphique ne fournit pas.
window-error-opengl-fix = Mettez à jour le pilote graphique, puis relancez { $app }.
# Toute autre cause, à signaler : $issues est l'adresse des issues du projet sur GitHub.
window-error-other = { $app } ne peut pas ouvrir sa fenêtre.
window-error-other-fix = Signalez-le sur GitHub avec son journal, pour qu'il soit corrigé : { $issues }
# Le chemin du fichier journal.
window-error-log = Journal : { $path }
# L'erreur, en anglais.
window-error-details = Détails : { $error }

## Déjà ouvert

# La même boîte de dialogue du système, avec le signe d'information, quand Exile Market est lancé alors qu'il tourne
# déjà : le second lancement quitte ensuite. $app est le nom de l'application.
already-open = { $app } est déjà ouvert.
# Où sa fenêtre peut être.
already-open-where = Sa fenêtre est peut-être réduite, ou derrière le jeu : cherchez-la dans la barre des tâches.
