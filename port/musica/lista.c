#include "lista.h"
static uint32_t siguiente(uint32_t *s) {
    *s = *s * UINT32_C(1664525) + UINT32_C(1013904223);
    return *s;
}
int dhd_lista_crear(DhdCancion salida[DHD_CANCIONES], unsigned cantidad,
                    DhdRelleno relleno, uint32_t semilla) {
    if (!salida || cantidad > DHD_CANCIONES ||
        (relleno != DHD_REPETIR && relleno != DHD_ORIGINALES)) return -1;
    unsigned originales[DHD_CANCIONES];
    for (unsigned i=0;i<DHD_CANCIONES;i++) originales[i]=i;
    for (unsigned i=DHD_CANCIONES-1;i>0;i--) {
        unsigned j=(siguiente(&semilla)>>8)%(i+1);
        unsigned t=originales[i]; originales[i]=originales[j]; originales[j]=t;
    }
    for (unsigned i=0;i<DHD_CANCIONES;i++) {
        if (i<cantidad) salida[i]=(DhdCancion){i,1};
        else if (cantidad && relleno==DHD_REPETIR)
            salida[i]=(DhdCancion){i%cantidad,1};
        else salida[i]=(DhdCancion){originales[i-cantidad],0};
    }
    return 0;
}
