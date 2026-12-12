package tr.taigalabs.cloud

import android.media.*
import android.media.projection.MediaProjection
import java.io.Closeable

/** API 29+ playback capture only. Never select a microphone as fallback. */
@android.annotation.TargetApi(29)
class PlaybackSound(private val projection: MediaProjection,
                    private val write: (ByteArray) -> Boolean,
                    private val failure: () -> Unit) : Closeable {
    @Volatile private var closed = false
    private val worker = Thread({
        var recorder: AudioRecord? = null
        try {
            val policy = AudioPlaybackCaptureConfiguration.Builder(projection)
                .addMatchingUsage(AudioAttributes.USAGE_MEDIA)
                .excludeUid(android.os.Process.myUid()).build()
            val format = AudioFormat.Builder().setSampleRate(48000)
                .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                .setChannelMask(AudioFormat.CHANNEL_IN_MONO).build()
            val min = AudioRecord.getMinBufferSize(48000, AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT)
            check(min > 0)
            recorder = AudioRecord.Builder().setAudioPlaybackCaptureConfig(policy)
                .setAudioFormat(format).setBufferSizeInBytes(maxOf(3840, min)).build()
            if (!closed) recorder.startRecording()
            val pcm = ByteArray(960)
            var pos = 0
            while (!closed) {
                val n = recorder.read(pcm, pos, pcm.size - pos, AudioRecord.READ_BLOCKING)
                check(n > 0)
                pos += n
                if (pos == pcm.size) {
                    if (closed || !write(pcm)) break
                    pos = 0
                }
            }
        } catch (_: Exception) {
            if (!closed) failure()
        } finally {
            runCatching { recorder?.stop() }
            recorder?.release()
        }
    }, "TaigaPlaybackCapture")
    fun start() = worker.start()
    fun active() = !closed && worker.isAlive
    override fun close() { closed = true }
}

class VideoSpeaker : Closeable {
    private var track: AudioTrack? = null
    fun play(frame: ByteArray) {
        check(frame.size == 965)
        val speaker = track ?: run {
            val min = AudioTrack.getMinBufferSize(48000, AudioFormat.CHANNEL_OUT_MONO,
                AudioFormat.ENCODING_PCM_16BIT)
            check(min > 0)
            AudioTrack.Builder().setAudioAttributes(AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_MEDIA).build())
                .setAudioFormat(AudioFormat.Builder().setSampleRate(48000)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT).build())
                .setBufferSizeInBytes(maxOf(3840, min)).build().also {
                    track = it
                    it.play()
                }
        }
        check(speaker.write(frame, 5, 960, AudioTrack.WRITE_NON_BLOCKING) >= 0)
    }
    override fun close() {
        runCatching { track?.pause(); track?.flush() }
        track?.release()
        track = null
    }
}
