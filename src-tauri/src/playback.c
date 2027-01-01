#include <errno.h>
#include <stdbool.h>
#include <string.h>
#include <AudioToolbox/AudioToolbox.h>
#include <stdatomic.h>
#include <unistd.h>

// One producer per SSH stream. AudioQueue returns each buffer after playback.
static void returned(void *ctx, AudioQueueRef queue, AudioQueueBufferRef buffer) {
    (void)ctx;
    (void)queue;
    atomic_store((atomic_bool *)buffer->mUserData, false);
}

// 20 ms per buffer, signed 16-bit stereo at 48 kHz. Bound the backlog so
// a slow or suspended output device cannot accumulate seconds of stale audio.
int play_krdp_pcm(int fd) {
    enum { count = 5, bytes = 960 * 4 };
    AudioStreamBasicDescription fmt = {
        .mSampleRate = 48000, .mFormatID = kAudioFormatLinearPCM,
        .mFormatFlags = kLinearPCMFormatFlagIsSignedInteger | kLinearPCMFormatFlagIsPacked,
        .mBytesPerPacket = 4, .mFramesPerPacket = 1, .mBytesPerFrame = 4,
        .mChannelsPerFrame = 2, .mBitsPerChannel = 16
    };
    AudioQueueRef queue;
    AudioQueueBufferRef buffers[count];
    atomic_bool busy[count];
    if (AudioQueueNewOutput(&fmt, returned, NULL, NULL, NULL, 0, &queue)) return -1;
    int result = -1;
    for (int i = 0; i < count; ++i) {
        atomic_init(&busy[i], false);
        if (AudioQueueAllocateBuffer(queue, bytes, &buffers[i])) goto done;
        buffers[i]->mUserData = &busy[i];
    }
    unsigned char frame[bytes];
    int next = 0;
    bool started = false;
    for (;;) {
        size_t used = 0;
        while (used < bytes) {
            ssize_t n = read(fd, frame + used, bytes - used);
            if (n < 0 && errno == EINTR) continue;
            if (n <= 0) {
                if (started && !n && !used) result = 0;
                goto done;
            }
            used += n;
        }
        if (atomic_load(&busy[next])) continue;
        AudioQueueBufferRef buffer = buffers[next];
        memcpy(buffer->mAudioData, frame, bytes);
        buffer->mAudioDataByteSize = bytes;
        atomic_store(&busy[next], true);
        if (AudioQueueEnqueueBuffer(queue, buffer, 0, NULL)) goto done;
        next = (next + 1) % count;
        if (!started && next == 2) {
            if (AudioQueueStart(queue, NULL)) goto done;
            started = true;
        }
    }
done:
    AudioQueueDispose(queue, true);
    return result;
}
