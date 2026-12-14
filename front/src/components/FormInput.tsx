import { JSX } from "@solidjs/web";
import { omit } from "solid-js";

type Props = JSX.InputHTMLAttributes<HTMLInputElement> & { label: string };

export function FormInput(props: Props) {
    const rest = omit(props, "label");
    return (
        <label>
            <p class="mb-1 font-semibold">{props.label}</p>
            <input {...rest} class="border-line w-full rounded-md border p-3" />
        </label>
    );
}
