import { JSX } from "@solidjs/web";
import { createUniqueId, omit, Show } from "solid-js";

type Props = JSX.InputHTMLAttributes<HTMLInputElement> & {
    label: string;
    aside?: { href: string; label: string };
};

export function FormInput(props: Props) {
    const rest = omit(props, "label", "aside");
    const id = createUniqueId();
    return (
        <>
            <div class="flex justify-between">
                <label for={id} class="font-semibold">
                    {props.label}
                </label>
                <Show when={props.aside}>
                    {(aside) => (
                        <a href={aside().href} class="cursor-pointer underline">
                            {aside().label}
                        </a>
                    )}
                </Show>
            </div>
            <input
                id={id}
                class="border-line aria-invalid:border-danger w-full rounded-md border p-3"
                {...rest}
            />
        </>
    );
}
