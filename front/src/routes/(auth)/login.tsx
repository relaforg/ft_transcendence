import { createSignal, Show } from "solid-js";
import { FormInput } from "../../components/FormInput";
import type { components } from "../../openapi_schema";
import { useNavigate, useSearchParams } from "@solidjs/router";
import { paths } from "../../router";
import OAuthButton from "../../components/OAuthButton";
import { shake } from "../../utils/shake";

type Login = components["schemas"]["Login"];

function LoginForm(props: { setEmail: (v: string) => void }) {
    const [err, setErr] = createSignal<string>();
    const [fieldErr, setFieldErr] = createSignal<Array<string>>();
    const navigate = useNavigate();
    const [search] = useSearchParams<{ email?: string }>();

    async function handleSubmit(
        e: SubmitEvent & { currentTarget: HTMLFormElement },
    ) {
        e.preventDefault();
        clearErr();
        const data = new FormData(e.currentTarget);
        const email = String(data.get("email"));
        const password = String(data.get("password"));

        const form = e.currentTarget;

        const expression: RegExp =
            /^(?=.{1,254}$)(?=.{1,64}@)[-!#$%&'*+/0-9=?A-Z^_`a-z{|}~]+(\.[-!#$%&'*+/0-9=?A-Z^_`a-z{|}~]+)*@[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?(\.[A-Za-z0-9]([A-Za-z0-9-]{0,61}[A-Za-z0-9])?)*$/;
        if (!expression.test(email)) {
            setErr("Invalid email");
            setFieldErr(["email"]);
            shake(form, ["email"]);
            return;
        }
        if (password.length > 128) {
            setErr("Password too long > 128");
            setFieldErr(["password"]);
            shake(form, ["password"]);
            return;
        }

        const body: Login = {
            email,
            password,
        };

        const res = await fetch("/api/auth/login", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify(body),
        });
        if (!res.ok) {
            if (res.status == 500) setErr("Server not available");
            else {
                setErr("Invalid credentials");
                setFieldErr(["email", "password"]);
                shake(form, ["email", "password"]);
            }
            return;
        }
        navigate(paths);
    }

    function clearErr() {
        setErr("");
        setFieldErr([]);
    }

    return (
        <form class="flex flex-col gap-3" onSubmit={handleSubmit}>
            <FormInput
                defaultValue={search.email}
                onInput={(e) => {
                    props.setEmail(e.currentTarget.value);
                    clearErr();
                }}
                name="email"
                type="text"
                label="E-mail"
                placeholder="nom@example.fr"
                required
                aria-invalid={
                    fieldErr()?.includes("email") ? "true" : undefined
                }
            />
            <FormInput
                onInput={clearErr}
                name="password"
                type="password"
                label="Mot de passe"
                aside={{ label: "Mot de passe oublié ?", href: "" }}
                required
                aria-invalid={
                    fieldErr()?.includes("password") ? "true" : undefined
                }
            />
            <button
                type="submit"
                class="text-on-accent bg-accent hover:bg-accent-hover cursor-pointer rounded-md p-3"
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
    const [search] = useSearchParams<{ email?: string }>();
    const [email, setEmail] = createSignal<string | undefined>(
        () => search.email,
    );
    return (
        <>
            <div class="bg-surface border-line mb-4 min-w-105 rounded-2xl border p-8">
                <h2 class="text-title mb-3 font-bold">Se connecter</h2>
                <LoginForm setEmail={setEmail} />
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
                <a
                    href={paths.register({ email: email() })}
                    class="cursor-pointer underline"
                >
                    Créer un compte
                </a>
            </div>
        </>
    );
}
