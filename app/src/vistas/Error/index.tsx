import { ErrorVista } from './ErrorVista';
import { useError } from './useError';

export function ErrorJuego() {
  const { estado, alEvento } = useError();
  return <ErrorVista estado={estado} alEvento={alEvento} />;
}
