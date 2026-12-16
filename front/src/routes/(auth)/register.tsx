import { createSignal, Show, Signal } from "solid-js";
import { FormInput } from "../../components/FormInput";
import type { components } from "../../openapi_schema";
import { useNavigate, useSearchParams } from "@solidjs/router";
import { paths } from "../../router";
import OAuthButton from "../../components/OAuthButton";
import { shake } from "../../utils/shake";

type Register = components["schemas"]["Register"];

function RegisterForm(props: { setEmail: (v: string) => void }) {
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
        const name = String(data.get("name"));
        const confirm_password = String(data.get("confirm_password"));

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
        if (password.length < 12) {
            setErr("Password too short < 12");
            setFieldErr(["password"]);
            shake(form, ["password"]);
            return;
        }
        if (password != confirm_password) {
            setErr("Passwords does not match");
            setFieldErr(["password", "confirm_password"]);
            shake(form, ["password", "confirm_password"]);
            return;
        }

        const body: Register = {
            email,
            password,
            name,
        };

        const res = await fetch("/api/auth/register", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify(body),
        });
        if (!res.ok) {
            if (res.status == 500) setErr("Server not available");
            else if (res.status == 409) {
                setErr("Email already in use");
                setFieldErr(["email"]);
                shake(form, ["email"]);
            } else setErr("Invalid form");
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
                onInput={clearErr}
                name="name"
                type="text"
                label="Prénom"
                required
                aria-invalid={fieldErr()?.includes("name") ? "true" : undefined}
            />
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
                required
                aria-invalid={
                    fieldErr()?.includes("password") ? "true" : undefined
                }
            />
            <FormInput
                onInput={clearErr}
                name="confirm_password"
                type="password"
                label="Confirmer le mot de passe"
                required
                aria-invalid={
                    fieldErr()?.includes("confirm_password")
                        ? "true"
                        : undefined
                }
            />
            <button
                type="submit"
                class="text-on-accent bg-accent hover:bg-accent-hover cursor-pointer rounded-md p-3"
            >
                Créer un compte
            </button>
            <Show when={err()}>
                <p class="text-danger text-center">{err()}</p>
            </Show>
        </form>
    );
}

export default function Register() {
    const [search] = useSearchParams<{ email?: string }>();
    const [email, setEmail] = createSignal<string | undefined>(
        () => search.email,
    );
    return (
        <>
            <div class="bg-surface border-line mb-4 min-w-105 rounded-2xl border p-8">
                <h2 class="text-title mb-3 font-bold">Créer un compte</h2>
                <RegisterForm setEmail={setEmail} />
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
                <span>Déjà un compte ?</span>
                <a
                    href={paths.login({ email: email() })}
                    class="cursor-pointer underline"
                >
                    Se connecter
                </a>
            </div>
        </>
    );
}
