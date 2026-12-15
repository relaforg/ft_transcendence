import { JSX } from "@solidjs/web";

export default function AuthLayout(props: { children?: JSX.Element }) {
    return (
        <div class="flex min-h-dvh flex-col justify-between px-6 py-7">
            <p class="text-muted text-body font-mono">[Nom]</p>
            <div class="grid place-items-center">
                <div>{props.children}</div>
            </div>
            <div class="flex justify-center gap-5">
                <a href="" class="text-muted cursor-pointer underline">
                    Confidentialité
                </a>
                <a href="" class="text-muted cursor-pointer underline">
                    Conditions d'utilisation
                </a>
                <a href="" class="text-muted cursor-pointer underline">
                    Mentions légales
                </a>
            </div>
        </div>
    );
}
