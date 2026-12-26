#ifndef DHD_LISTA_MUSICAL_H
#define DHD_LISTA_MUSICAL_H
#include <stdint.h>
#define DHD_CANCIONES 20
typedef enum { DHD_REPETIR, DHD_ORIGINALES } DhdRelleno;
typedef struct { unsigned indice; unsigned personalizada; } DhdCancion;
/* Devuelve 0 si es valida, -1 si los argumentos son invalidos.
   Los indices personalizados corresponden a archivos ya convertidos. */
int dhd_lista_crear(DhdCancion salida[DHD_CANCIONES], unsigned cantidad,
                    DhdRelleno relleno, uint32_t semilla);
#endif
