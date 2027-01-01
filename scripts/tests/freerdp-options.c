#include <assert.h>
#include <string.h>
#include <freerdp/client/cmdline.h>
#include <freerdp/locale/keyboard.h>
#include <freerdp/settings.h>

int main(int argc, char **argv)
{
    rdpSettings *s = freerdp_settings_new(0);
    assert(s);
    assert(freerdp_client_settings_parse_command_line_arguments(s, argc, argv, FALSE) == 0);
    if (argc > 3 && !strcmp(argv[3], "/gfx:AVC420")) {
        assert(freerdp_settings_get_uint32(s, FreeRDP_ColorDepth) == 32);
        assert(freerdp_settings_get_bool(s, FreeRDP_SupportGraphicsPipeline));
        assert(freerdp_settings_get_bool(s, FreeRDP_GfxH264));
        assert(!freerdp_settings_get_bool(s, FreeRDP_GfxAVC444));
        assert(!freerdp_settings_get_bool(s, FreeRDP_GfxAVC444v2));
        assert(!freerdp_settings_get_bool(s, FreeRDP_AudioPlayback));
        assert(freerdp_settings_get_bool(s, FreeRDP_DynamicResolutionUpdate));
        freerdp_settings_free(s);
        return 0;
    }
    if (argc == 2 || (argc == 4 && !strcmp(argv[2], "/bpp:32"))) {
        assert(freerdp_settings_get_uint32(s, FreeRDP_ColorDepth) == 32);
        assert(freerdp_settings_get_bool(s, FreeRDP_SupportGraphicsPipeline));
        freerdp_settings_free(s);
        return 0;
    }
    const char *map = freerdp_settings_get_string(s, FreeRDP_KeyboardRemappingList);
    assert(map);
    FREERDP_REMAP_TABLE *table = freerdp_keyboard_remap_string_to_list(map);
    assert(table);
    assert(freerdp_keyboard_remap_key(table, 41) == 86);
    assert(freerdp_keyboard_remap_key(table, 86) == 41);
    assert(freerdp_keyboard_remap_key(table, 42) == 42);
    if (argc > 3)
        assert(freerdp_settings_get_uint32(s, FreeRDP_KeyboardLayout) == 0x407);
    freerdp_keyboard_remap_free(table);
    freerdp_settings_free(s);
    return 0;
}
