<!-- languages -->
[日本語](player-manual.md) | [English](player-manual.en.md) | [Español](player-manual.es.md) | [简体中文](player-manual.zh-Hans.md) | [繁體中文](player-manual.zh-Hant.md) | [العربية](player-manual.ar.md) | [हिन्दी](player-manual.hi.md) | [한국어](player-manual.ko.md) | **Français** | [Português (Brasil)](player-manual.pt-BR.md)

# Utiliser le lanceur de jeux

> Traduit de [l'original japonais](player-manual.md). Il s'agit d'une traduction préliminaire, non relue par un locuteur natif. En cas d'erreur, l'original japonais fait foi.

Cette page est commune aux lanceurs de tous les cercles.

Le lanceur est une application qui démarre vos jeux et récupère leurs mises à jour. Il est créé pour chaque cercle (créateur) et affiche les jeux de ce cercle.
Pour savoir comment jouer, consultez le guide inclus dans chaque jeu.

## L'ouvrir

- **mac** : ouvrez le dmg distribué, faites glisser le lanceur dans « Applications », puis lancez-le.
  La première fois, « … n'a pas été ouvert » s'affiche (l'application n'est pas notariée par Apple).
  Ouvrez « Réglages Système » → « Confidentialité et sécurité » et cliquez sur « Ouvrir quand même », en bas.
  Ce message n'apparaît plus à partir de la deuxième fois.
- **Windows** : décompressez le zip distribué, laissez les deux fichiers (`xxx.exe` et `xxx.shelf-config.json`) **dans le même dossier**, puis double-cliquez sur l'exe.
  Ne le lancez pas directement depuis l'intérieur du zip (il ne pourrait pas lire le fichier de paramètres et ne démarrerait pas). Si vous renommez l'exe, donnez le même nom au fichier de paramètres.

Mise à jour du lanceur lui-même : si le cercle l'a configurée, le lanceur recherche une nouvelle version de lui-même à chaque démarrage, se met à jour automatiquement et redémarre.
En cas d'échec, la raison s'affiche à l'écran (vous pouvez continuer à utiliser le lanceur).

Vous pouvez changer la langue d'affichage avec « Langue », en haut. Par défaut, elle suit la langue du système.

## Lire l'écran

Au démarrage, les jeux du cercle s'affichent sous forme de cartes. Les jeux déjà installés sont en haut, les autres en bas.
« Rechercher des mises à jour », en haut, récupère de nouveau les dernières informations.
Sans connexion, il affiche les informations de la fois précédente. Si « Rechercher des mises à jour » ou « Réessayer » échoue, la raison s'affiche.

En haut de chaque carte figure une version. « 1.2.0 → 1.3.0 » signifie « votre version → la dernière version », « v1.3.0 » est votre version et « Dernière : 1.3.0 » est la version distribuée.

L'état affiché sous la description signifie ceci.

| Affichage | Signification | Ce que vous pouvez faire |
|---|---|---|
| ✓ À jour | La dernière version est installée | « Lancer » |
| Mise à jour disponible | Une version plus récente existe | « Mettre à jour », « Lancer » |
| Mise à jour disponible (migration) | Une mise à jour vous fait passer à la version adaptée à votre environnement (type de processeur) | « Mettre à jour », « Lancer » |
| Aucune mise à jour pour ce système | Il n'existe pas encore de version plus récente pour votre système | « Lancer » |
| Confirmation requise | Il est installé, mais il n'a pas pu être vérifié automatiquement comme version d'origine | « Lancer » / « Choisir l'installateur d'origine » (ci-dessous) / ouvrir la page d'achat / « En savoir plus » |
| Version complète non vérifiable | Une version qui ne peut pas être confirmée comme version complète, par exemple d'essai, est installée | ouvrir la page d'achat / « En savoir plus » (cette page) / « Lancer » |
| Distribution en événement uniquement | Le jeu n'est distribué que lors d'événements | – |
| Vérification impossible | Les dernières informations n'ont pas pu être obtenues | « Réessayer » (et « Lancer » s'il est installé) |
| Aucune information de distribution | Les dernières informations ne mentionnent pas ce jeu | « Lancer » s'il est installé |
| (rien) | Pas encore installé | Ouvrir le site de distribution |

## Mettre à jour

1. Cliquez sur « Mettre à jour ». La progression du téléchargement s'affiche sur la carte. Pour l'arrêter, cliquez sur « Annuler ».
2. Le fichier téléchargé est comparé à la valeur enregistrée par le diffuseur avant d'être utilisé. S'ils ne correspondent pas, il n'est pas exécuté.
3. Si l'installation se fait automatiquement, c'est terminé. Sinon, le fichier téléchargé est ouvert. Suivez les instructions affichées.

Sous Windows, si le programme d'installation n'apparaît pas ou si « Accès refusé » s'affiche, un logiciel de sécurité l'a peut-être bloqué.
Avec Avast, ajoutez le dossier de téléchargement `%LOCALAPPDATA%\com.famibee.appshelf\downloads` dans « Paramètres » → « Général » → « Exceptions », puis cliquez de nouveau sur « Mettre à jour ».
Lors de l'ajout du dossier, un écran rouge peut avertir « Cette exception est trop large ». Pas d'inquiétude : l'avertissement apparaît parce que vous désignez un dossier entier et non un fichier.
Vérifiez que le nom du dossier est bien celui indiqué ci-dessus avant de continuer.
Les dossiers placés dans les exceptions ne sont pas analysés ; retirez-le des exceptions une fois la mise à jour terminée.
L'enregistrement d'une exception relève de votre jugement et de votre responsabilité. L'auteur du générateur de lanceurs n'est pas responsable des dommages causés par l'enregistrement d'une exception ou par l'utilisation du lanceur.

Lorsque plusieurs jeux peuvent être mis à jour, « Mettre à jour N jeux », en haut, les met à jour l'un après l'autre.
Si vous cliquez sur « Mettre à jour » pour un autre jeu pendant une mise à jour, « En attente… » s'affiche et la mise à jour commence quand la précédente est terminée. Vous pouvez aussi « Annuler » pendant l'attente.

Si « Échec du téléchargement » s'affiche, la cause vient du diffuseur (par exemple, le fichier n'est pas en ligne) ou d'un problème de réseau.
Patientez un peu, puis cliquez de nouveau sur « Mettre à jour ». Si le problème persiste, signalez-le via « Signaler un problème », en bas de l'écran.

## Quand « Confirmation requise » s'affiche

Ce message apparaît lorsque l'application ne peut pas confirmer automatiquement, d'après son contenu, qu'il s'agit d'une version d'origine, par exemple pour une version ancienne.
Cliquez sur « Choisir l'installateur d'origine » et sélectionnez l'installateur utilisé lors de l'achat (.dmg sous mac, .exe sous Windows).
S'il correspond à une ancienne version d'origine, « Vérifié. Mettre à jour vers la dernière version ? » s'affiche. Cliquez sur « Mettre à jour » pour télécharger et installer la dernière version.
Si les informations sur la dernière version n'ont pas pu être obtenues, ou s'il n'existe pas de distribution pour votre système, cela est indiqué.
S'il ne correspond pas, utilisez le bouton de la boutique ou « En savoir plus ».

Le résultat n'est pas enregistré. Si vous cliquez sur « Annuler », sélectionnez de nouveau l'installateur.

## Quand « Version complète non vérifiable » s'affiche

Une version qui ne peut pas être confirmée comme version complète, par exemple d'essai, est installée. Procurez-vous la version complète avec le bouton de la boutique.

## En cas de problème

En bas de l'écran figurent le site officiel du cercle, l'endroit où signaler les problèmes et ses coordonnées. Adressez-y vos questions sur les jeux et leur distribution.
