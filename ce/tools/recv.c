/* Lists the calculator's variables; with a folder argument, copies its ROMData AppVars there. Never writes to the calculator. */
#include <stdio.h>
#include <string.h>
#include <ticables.h>
#include <tifiles.h>
#include <ticalcs.h>
int main(int argc, char **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    ticables_library_init(); tifiles_library_init(); ticalcs_library_init();
    CableHandle *cable = ticables_handle_new(CABLE_USB, PORT_1);
    CalcHandle *calc = ticalcs_handle_new(CALC_TI84PCE_USB);
    if (!cable || !calc) { puts("no handle"); return 1; }
    ticables_options_set_timeout(cable, 100);
    int e = ticalcs_cable_attach(calc, cable);
    if (e) { printf("attach error %d\n", e); return 1; }
    e = ticalcs_calc_isready(calc);
    printf("handshake: %d\n", e);
    if (e) { ticalcs_cable_detach(calc); return 1; }
    uint32_t ram = 0, flash = 0;
    if (!ticalcs_calc_get_memfree(calc, &ram, &flash)) printf("free: ram %u archive %u\n", ram, flash);
    GNode *vars = NULL, *apps = NULL;
    e = ticalcs_calc_get_dirlist(calc, &vars, &apps);
    int bad = e != 0;
    if (e) printf("list error %d\n", e);
    for (GNode *f = vars ? vars->children : NULL; f; f = f->next)
        for (GNode *n = f->children; n; n = n->next) {
            VarEntry *v = n->data;
            printf("%-10s type %02x size %u %s\n", v->name, v->type, v->size, v->attr ? "archived" : "ram");
            if (argc < 2 || strncmp(v->name, "ROMData", 7) || v->type != 0x15) continue;
            FileContent *c = tifiles_content_create_regular(CALC_TI84PCE_USB);
            char path[1024];
            snprintf(path, sizeof path, "%s/%s.8xv", argv[1], v->name);
            e = ticalcs_calc_recv_var(calc, MODE_NORMAL, c, v);
            if (!e) e = tifiles_file_write_regular(path, c, NULL);
            printf("  copy %s: %s\n", v->name, e ? "FAILED" : "ok");
            bad |= e != 0;
            tifiles_content_delete_regular(c);
        }
    ticalcs_cable_detach(calc);
    return bad;
}
