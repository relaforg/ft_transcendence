export default function OAuthButton(props: { label: string; img: string }) {
    return (
        <div>
            <button class="border-line hover:bg-line-soft flex w-full cursor-pointer justify-center gap-3 rounded-md border p-3">
                <img src={props.img} class="max-w-5" />
                Continuer avec le compte {props.label}
            </button>
        </div>
    );
}
