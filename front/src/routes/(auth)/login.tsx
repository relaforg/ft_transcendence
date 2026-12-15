import { FormInput } from "../../components/FormInput";

function OAuthButton(props: { label: string; img: string }) {
    return (
        <div>
            <button class="border-line flex w-full cursor-pointer justify-center gap-3 rounded-md border p-3">
                <img src={props.img} class="max-w-5" />
                Continuer avec le compte {props.label}
            </button>
        </div>
    );
}

export default function Login() {
    return (
        <>
            <div class="bg-surface border-line mb-4 min-w-105 rounded-2xl border p-8">
                <h2 class="text-title mb-3 font-bold">Se connecter</h2>
                <form class="flex flex-col gap-3">
                    <FormInput
                        type="text"
                        label="E-mail"
                        placeholder="nom@example.fr"
                    />
                    <FormInput
                        type="password"
                        label="Mot de passe"
                        aside={{ label: "Mot de passe oublié ?", href: "" }}
                    />
                    <button
                        type="submit"
                        class="text-on-accent bg-accent cursor-pointer rounded-md p-3"
                    >
                        Se connecter
                    </button>
                </form>
                <div class="my-4 flex items-center gap-3">
                    <span class="bg-line h-px flex-1" />
                    <span>ou</span>
                    <span class="bg-line h-px flex-1" />
                </div>
                <div class="flex flex-col gap-3">
                    <OAuthButton label="42" img="/42.svg" />
                    <OAuthButton label="Google" img="/google.svg" />
                    <OAuthButton label="Github" img="/github.svg" />
                </div>
            </div>
            <div class="flex justify-center gap-1">
                <span>Pas encore de compte ?</span>
                <a href="" class="cursor-pointer underline">
                    Créer un compte
                </a>
            </div>
        </>
    );
}
