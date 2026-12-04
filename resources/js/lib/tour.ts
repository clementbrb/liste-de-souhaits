import { router } from '@inertiajs/svelte';
import { driver, type Config, type DriveStep } from 'driver.js';
import 'driver.js/dist/driver.css';

export function markTutorialSeen() {
    router.post('/tutorial/seen', {}, { preserveScroll: true, preserveState: true });
}

interface TourOptions {
    // false quand on relance le tour manuellement via « Revoir le tutoriel ».
    markSeen?: boolean;
}

// Relance le tour sur la page courante (ou ramène à l'accueil puis lance le tour).
export function replayTour(currentComponent: string) {
    if (currentComponent === 'MyGifts') {
        startMyGiftsTour({ markSeen: false });
    } else if (currentComponent === 'Dashboard') {
        startDashboardTour({ markSeen: false });
    } else {
        router.visit('/', {
            viewTransition: true,
            onSuccess: () => setTimeout(() => startDashboardTour({ markSeen: false }), 500),
        });
    }
}

const baseConfig: Config = {
    showProgress: true,
    progressText: '{{current}} / {{total}}',
    nextBtnText: 'Suivant',
    prevBtnText: 'Précédent',
    doneBtnText: "C'est parti !",
    closeBtnLabel: 'Passer le tutoriel',
    allowClose: true,
    popoverClass: 'tour-popover',
};

export function startDashboardTour(options: TourOptions = {}) {
    const markSeen = options.markSeen ?? true;
    const steps: DriveStep[] = [
        {
            popover: {
                title: 'Bienvenue sur ta liste de Noël !',
                description:
                    "Ce petit tour te montre les fonctions principales. Tu crées ta liste de souhaits, et les autres membres voient tes souhaits pour indiquer ce qu'ils t'offrent — sans que tu saches lequel.",
                side: 'bottom',
            },
        },
        {
            element: '#tour-nav-my-list',
            popover: {
                title: 'Ta liste',
                description: "Le bouton « Ma liste » t'emmène à la page où tu ajoutes et gères tes souhaits.",
                side: 'bottom',
                align: 'start',
            },
        },
        {
            element: '#tour-my-list',
            popover: {
                title: 'Ma liste, sur l\u2019accueil',
                description: 'Retrouve ici tes propres souhaits.',
                side: 'bottom',
                align: 'start',
            },
        },
        {
            element: '#tour-manage-list',
            popover: {
                title: 'Ajouter un souhait',
                description:
                    "Clique sur « Gérer ma liste » : un formulaire te permet d'ajouter un souhait (nom, lien, prix, niveau d'envie en étoiles...). La suite du tutoriel t'y emmène.",
                side: 'bottom',
                align: 'end',
            },
        },
        {
            element: '#tour-others',
            popover: {
                title: 'Les souhaits des autres membres',
                description:
                    "Ici apparaissent les souhaits de toute la famille, triés par niveau d'envie. Comme c'est ta première connexion, des exemples fictifs sont affichés.",
                side: 'top',
                align: 'start',
            },
        },
        {
            element: '#tour-others li',
            skipMissingElement: true,
            popover: {
                title: 'Chaque souhait en détail',
                description:
                    "Nom, description, prix, neuf ou occasion, et le niveau d'envie en étoiles. Tu peux aussi discuter anonymement d'un souhait avec celui qui l'a ajouté.",
                side: 'left',
                align: 'start',
            },
        },
        {
            element: '#tour-others .aura button',
            skipMissingElement: true,
            popover: {
                title: 'Réserver un cadeau',
                description:
                    "Clique sur « Je m'occupe de ce souhait » pour indiquer aux autres que tu t'en charges : le souhait passe alors en « Acheté » pour tout le monde.",
                side: 'left',
                align: 'start',
            },
        },
        {
            element: '#tour-manage-list',
            popover: {
                title: 'Dernière étape',
                description: 'Tu sais tout ! Ajoute maintenant ton premier souhait sur ta liste.',
                side: 'bottom',
                align: 'end',
                nextBtnText: 'Aller sur ma liste',
                onNextClick: (_element, _step, opts) => {
                    opts.driver.destroy();
                    router.visit('/my-gifts', {
                        viewTransition: true,
                        onSuccess: () => {
                            // En mode auto, AppTour relance la phase 2 (le flag n'est pas encore posé).
                            // En mode « revoir le tutoriel », on la relance ici explicitement.
                            if (!markSeen) setTimeout(() => startMyGiftsTour({ markSeen: false }), 500);
                        },
                    });
                },
            },
        },
    ];

    const tour = driver({
        ...baseConfig,
        steps,
        onDestroyed: (_element, _step, opts) => {
            // "api" = on a enchaîné sur la page « Ma liste » : le tutoriel continue là-bas.
            if (markSeen && opts.reason !== 'api') {
                markTutorialSeen();
            }
        },
    });

    tour.drive();
}

export function startMyGiftsTour(options: TourOptions = {}) {
    const markSeen = options.markSeen ?? true;
    const steps: DriveStep[] = [
        {
            element: '#tour-add-form',
            skipMissingElement: true,
            popover: {
                title: 'Ajouter un souhait',
                description:
                    "Donne un nom à ton souhait, et complète si tu veux : description, lien vers la boutique, prix, neuf ou d'occasion.",
                side: 'bottom',
                align: 'start',
            },
        },
        {
            element: '#tour-desire-level',
            skipMissingElement: true,
            popover: {
                title: "Niveau d'envie",
                description:
                    "De 1 à 5 étoiles : plus il y en a, plus les autres sauront à quel point tu tiens à ce cadeau. Les souhaits des autres sont d'ailleurs triés selon ce niveau.",
                side: 'left',
                align: 'start',
            },
        },
        {
            element: '#tour-gifts-list',
            skipMissingElement: true,
            popover: {
                title: 'Tes souhaits',
                description:
                    'Ta liste apparaît ici : tu peux modifier ou supprimer un souhait, ouvrir une discussion, ou le marquer « Reçu, merci ! » une fois Noël passé.',
                side: 'top',
                align: 'start',
            },
        },
        {
            popover: {
                title: "C'est noté !",
                description:
                    "Ce tutoriel ne s'affiche qu'à ta première connexion, mais tu peux le relancer à tout moment avec le bouton « Revoir le tutoriel » dans l'en-tête. Bonne préparation de Noël !",
                side: 'bottom',
            },
        },
    ];

    const tour = driver({
        ...baseConfig,
        steps,
        onDestroyed: () => {
            if (markSeen) markTutorialSeen();
        },
    });

    tour.drive();
}
