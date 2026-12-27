import {
    InvalidDomainError,
    NotSupportedError,
    PasskeyExistsError,
    ServerError,
    UserCancelledError,
} from '@laravel/passkeys';
import { useT } from '@/lib/t';

/** Lo que le ha pasado a la ceremonia, dicho para quien la intentó. */
export function usePasskeyError() {
    const t = useT();

    return (error: unknown) => {
        if (error instanceof UserCancelledError) {
            return t('Has cancelado la operación o el dispositivo no la ha confirmado.');
        }
        if (error instanceof NotSupportedError) {
            return t('Este navegador no admite passkeys.');
        }
        if (error instanceof PasskeyExistsError) {
            return t('Este dispositivo ya tiene una passkey registrada en tu cuenta.');
        }
        if (error instanceof InvalidDomainError) {
            return t('Las passkeys no se pueden usar en este dominio.');
        }
        if (error instanceof ServerError && error.status === 422) {
            return error.message;
        }

        return t('No hemos podido completar la operación. Inténtalo de nuevo.');
    };
}
