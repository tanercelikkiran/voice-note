#ifndef VOICE_NOTE_BRIDGE_H
#define VOICE_NOTE_BRIDGE_H

#include <stdint.h>

int vn_vad_init(double threshold, unsigned long hangover_frames);
int vn_vad_process(const int16_t *samples, unsigned long len);
void vn_vad_reset(void);

char* vn_parse_rules(const char *transcript);
void vn_free_string(char *s);

int vn_storage_init(const char *dir);
char* vn_save_note(const char *title, const char *content);
char* vn_update_note(const char *id, const char *title, const char *content);
int vn_delete_note(const char *id);
char* vn_list_notes(void);
char* vn_search_notes(const char *query);
char* vn_get_note(const char *id);
char* vn_version(void);

#endif
