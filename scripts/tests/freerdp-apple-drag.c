/* Native regression tests for the patched FreeRDP macOS drag download path.
 * Build/run with scripts/test-freerdp-backend.sh after building the backend.
 * Uses an in-memory clipboard channel; never reads the user's pasteboard. */
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <freerdp/freerdp.h>
#include <freerdp/client/cliprdr.h>
#include <freerdp/client/client_cliprdr_file.h>
#include <freerdp/utils/cliprdr_utils.h>
#include <winpr/string.h>

static const char payload[] = "RemoteDeskRDP file contents\n";
typedef struct
{
    freerdp* instance;
    CliprdrFileContext* file;
    CliprdrClientContext channel;
    BYTE* descriptors;
    UINT32 descriptor_size;
    unsigned requests;
    BOOL stale_list;
    BOOL stale_contents;
    BOOL failed_response;
} Fixture;

static UINT contents(CliprdrClientContext* channel, const CLIPRDR_FILE_CONTENTS_REQUEST* request)
{
    Fixture* f = channel->handle;
    f->requests++;
    if (f->stale_contents)
        assert(cliprdr_file_context_notify_new_server_format_list(f->file) == 0);
    assert(request->dwFlags == FILECONTENTS_RANGE);
    assert(request->nPositionHigh == 0);
    assert(request->nPositionLow == 0);
    CLIPRDR_FILE_CONTENTS_RESPONSE response = { 0 };
    response.common.msgFlags = f->failed_response ? CB_RESPONSE_FAIL : CB_RESPONSE_OK;
    response.streamId = request->streamId;
    response.cbRequested = sizeof(payload) - 1;
    response.requestedData = (const BYTE*)payload;
    return channel->ServerFileContentsResponse(channel, &response);
}

static const void* descriptors(void* userdata, const char* mime, size_t* size)
{
    Fixture* f = userdata;
    assert(strcmp(mime, "FileGroupDescriptorW") == 0);
    if (f->stale_list)
        assert(cliprdr_file_context_notify_new_server_format_list(f->file) == 0);
    *size = f->descriptor_size;
    return f->descriptors;
}

static void descriptor(FILEDESCRIPTORW* entry, const char* name, BOOL directory)
{
    memset(entry, 0, sizeof(*entry));
    entry->dwFlags = FD_ATTRIBUTES | FD_FILESIZE;
    entry->dwFileAttributes = directory ? FILE_ATTRIBUTE_DIRECTORY : FILE_ATTRIBUTE_NORMAL;
    entry->nFileSizeLow = directory ? 0 : sizeof(payload) - 1;
    assert(ConvertUtf8ToWChar(name, entry->cFileName, 260) > 0);
}

static void init(Fixture* f, const FILEDESCRIPTORW* files, UINT32 count)
{
    memset(f, 0, sizeof(*f));
    f->instance = freerdp_new();
    assert(f->instance && freerdp_context_new(f->instance));
    f->channel.handle = f;
    f->channel.rdpcontext = f->instance->context;
    f->channel.ClientFileContentsRequest = contents;
    f->file = cliprdr_file_context_new(NULL);
    assert(f->file && cliprdr_file_context_init(f->file, &f->channel));
    assert(cliprdr_serialize_file_list(files, count, &f->descriptors, &f->descriptor_size) == 0);
}

static void finish(Fixture* f)
{
    assert(cliprdr_file_context_uninit(f->file, &f->channel));
    cliprdr_file_context_free(f->file);
    free(f->descriptors);
    freerdp_context_free(f->instance);
    freerdp_free(f->instance);
}

static void verify_contents(const char* path)
{
    FILE* fp = fopen(path, "rb");
    assert(fp);
    char data[sizeof(payload)] = { 0 };
    assert(fread(data, 1, sizeof(data), fp) == sizeof(payload) - 1);
    assert(strcmp(data, payload) == 0);
    assert(fclose(fp) == 0);
}

int main(void)
{
    FILEDESCRIPTORW files[3];
    descriptor(&files[0], "Folder", TRUE);
    descriptor(&files[1], "Folder\\Grüße.txt", FALSE);
    descriptor(&files[2], "Windows 11.txt", FALSE);
    Fixture f;
    init(&f, files, 3);
    char* paths = cliprdr_file_context_download_server_files(f.file, descriptors, &f);
    assert(paths && f.requests == 2);
    char* second = strchr(paths, '\n');
    assert(second && !strchr(second + 1, '\n'));
    *second++ = '\0';
    char child[4096];
    assert(snprintf(child, sizeof(child), "%s/Grüße.txt", paths) < (int)sizeof(child));
    verify_contents(child);
    verify_contents(second);
    free(paths);
    finish(&f);

    init(&f, &files[2], 1);
    f.stale_list = TRUE;
    assert(!cliprdr_file_context_download_server_files(f.file, descriptors, &f));
    assert(f.requests == 0);
    finish(&f);

    init(&f, &files[2], 1);
    f.stale_contents = TRUE;
    assert(!cliprdr_file_context_download_server_files(f.file, descriptors, &f));
    assert(f.requests == 1);
    finish(&f);

    init(&f, &files[2], 1);
    f.failed_response = TRUE;
    assert(!cliprdr_file_context_download_server_files(f.file, descriptors, &f));
    assert(f.requests == 1);
    finish(&f);

    descriptor(&files[0], "bad\nname.txt", FALSE);
    init(&f, files, 1);
    assert(!cliprdr_file_context_download_server_files(f.file, descriptors, &f));
    assert(f.requests == 0);
    finish(&f);

    descriptor(&files[0], "..\\escape.txt", FALSE);
    init(&f, files, 1);
    assert(!cliprdr_file_context_download_server_files(f.file, descriptors, &f));
    assert(f.requests == 0);
    finish(&f);
    puts("PASS: files and nested directories, Unicode, clipboard generations, failed downloads and unsafe paths");
    return 0;
}
