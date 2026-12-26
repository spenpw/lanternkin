/* send FILE...: sends files to the calculator one by one, and waits up to three minutes when it asks to garbage collect. */
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <ticables.h>
#include <tifiles.h>
#include <ticalcs.h>
int main(int argc, char **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    ticables_library_init(); tifiles_library_init(); ticalcs_library_init();
    CableHandle *cable = ticables_handle_new(CABLE_USB, PORT_1);
    CalcHandle *calc = ticalcs_handle_new(CALC_TI84PCE_USB);
    ticables_options_set_timeout(cable, 1800); /* tenths of a second */
    int e = ticalcs_cable_attach(calc, cable);
    if (!e) e = ticalcs_calc_isready(calc);
    if (e) { printf("not ready: %d\n", e); return 1; }
    for (int i = 1; i < argc && !e; i++) {
        FileContent *c = tifiles_content_create_regular(CALC_TI84PCE_USB);
        e = tifiles_file_read_regular(argv[i], c);
        if (e) { printf("can't read %s: %d\n", argv[i], e); break; }
        printf("%s... ", argv[i]);
        time_t t = time(NULL);
        e = ticalcs_calc_send_var(calc, MODE_NORMAL, c);
        printf("%s (%d) after %lds\n", e ? "FAILED" : "sent", e, (long)(time(NULL) - t));
        tifiles_content_delete_regular(c);
    }
    ticalcs_cable_detach(calc);
    puts(e ? "STOPPED" : "ALL SENT");
    return e != 0;
}
