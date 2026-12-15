import { createSignal, Show } from "solid-js";
import { FormInput } from "../../components/FormInput";
import type { components } from "../../openapi_schema";
import { useNavigate } from "@solidjs/router";
import { paths } from "../../router";

type Login = components["schemas"]["Login"];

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

function LoginForm() {
    const [err, setErr] = createSignal<string>();
    const navigate = useNavigate();

    async function handleSubmit(
        e: SubmitEvent & { currentTarget: HTMLFormElement },
    ) {
        e.preventDefault();
        const data = new FormData(e.currentTarget);
        const body: Login = {
            email: String(data.get("email")),
            password: String(data.get("password")),
        };

        const res = await fetch("/api/auth/login", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify(body),
        });
        if (!res.ok) {
            if (res.status == 500) setErr("Server not available");
            else setErr("Invalid credentials");
            return;
        }
        navigate(paths);
    }

    function clearErr() {
        setErr("");
    }

    return (
        <form class="flex flex-col gap-3" onSubmit={handleSubmit}>
            <FormInput
                onInput={clearErr}
                name="email"
                type="text"
                label="E-mail"
                placeholder="nom@example.fr"
            />
            <FormInput
                onInput={clearErr}
                name="password"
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
            <Show when={err()}>
                <p class="text-danger text-center">{err()}</p>
            </Show>
        </form>
    );
}

export default function Login() {
    return (
        <>
            <div class="bg-surface border-line mb-4 min-w-105 rounded-2xl border p-8">
                <h2 class="text-title mb-3 font-bold">Se connecter</h2>
                <LoginForm />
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
