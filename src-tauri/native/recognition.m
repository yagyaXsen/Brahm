#import <AVFoundation/AVFoundation.h>
#import <Speech/Speech.h>
#include <stdint.h>

// All session state and callbacks run on the app's main queue. The input tap
// only appends a buffer to its own request. No audio is written to a file.
typedef void (*VoiceEvent)(uint64_t token, int event, const char *text);
static uint64_t session;
static VoiceEvent notify;
static AVAudioEngine *engine;
static SFSpeechRecognizer *recognizer;
static SFSpeechAudioBufferRecognitionRequest *request;
static SFSpeechRecognitionTask *task;
static BOOL capture;
static BOOL sawText;

enum { LISTENING = 1, PROCESSING, RESULT, DENIED, UNAVAILABLE, TIMEOUT, FAILED, REVIEW };

static void stopCapture(void) {
    if (capture) {
        [engine stop];
        [engine.inputNode removeTapOnBus:0];
        capture = NO;
    }
    engine = nil;
}

void brahm_voice_cancel(uint64_t token) {
    if (session != token) return;
    session = 0;
    stopCapture();
    [task cancel];
    task = nil;
    recognizer = nil;
    request = nil;
    sawText = NO;
}

static void finish(uint64_t token, int event, NSString *text) {
    if (session != token) return;
    VoiceEvent callback = notify;
    brahm_voice_cancel(token);
    callback(token, event, text.UTF8String);
}

void brahm_voice_submit(uint64_t token) {
    if (session != token || !capture) return;
    stopCapture();
    [request endAudio];
    notify(token, PROCESSING, NULL);
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 2 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
        if (session == token) finish(token, sawText ? FAILED : TIMEOUT, nil);
    });
}

static void begin(uint64_t token) {
    if (session != token) return;
    engine = [AVAudioEngine new];
    AVAudioInputNode *input = engine.inputNode;
    AVAudioFormat *format = [input outputFormatForBus:0];
    if (format.sampleRate <= 0 || format.channelCount == 0) {
        finish(token, UNAVAILABLE, nil);
        return;
    }
    request = [SFSpeechAudioBufferRecognitionRequest new];
    request.requiresOnDeviceRecognition = YES;
    request.shouldReportPartialResults = YES;
    request.taskHint = SFSpeechRecognitionTaskHintConfirmation;
    SFSpeechAudioBufferRecognitionRequest *currentRequest = request;
    task = [recognizer recognitionTaskWithRequest:request resultHandler:
        ^(SFSpeechRecognitionResult *result, NSError *error) {
        dispatch_async(dispatch_get_main_queue(), ^{
            if (session != token) return;
            NSString *text = result.bestTranscription.formattedString;
            sawText = sawText || text.length > 0;
            if (result.isFinal && text.length > 0) {
                // Keep low-confidence candidates for explicit visual review only.
                for (SFTranscriptionSegment *segment in result.bestTranscription.segments) {
                    if (segment.confidence < 0.5) {
                        finish(token, REVIEW, text);
                        return;
                    }
                }
                finish(token, RESULT, text);
            } else if (error || result.isFinal) {
                finish(token, (capture || sawText) ? FAILED : TIMEOUT, nil);
            }
        });
    }];
    [input installTapOnBus:0 bufferSize:1024 format:format
        block:^(AVAudioPCMBuffer *buffer, AVAudioTime *time) {
            [currentRequest appendAudioPCMBuffer:buffer];
        }];
    capture = YES;
    [engine prepare];
    if (![engine startAndReturnError:nil]) {
        finish(token, FAILED, nil);
        return;
    }
    notify(token, LISTENING, NULL);
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 8 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
        brahm_voice_submit(token);
    });
}

void brahm_voice_begin(uint64_t token, bool ask, bool hindi, VoiceEvent callback) {
    if (session) brahm_voice_cancel(session);
    session = token;
    notify = callback;
    NSString *locale = hindi ? @"hi-IN" : @"en-US";
    // Return to Rust before emitting any events.
    dispatch_async(dispatch_get_main_queue(), ^{
        if (session != token) return;
        recognizer = [[SFSpeechRecognizer alloc]
            initWithLocale:[[NSLocale alloc] initWithLocaleIdentifier:locale]];
        if (!recognizer || !recognizer.isAvailable || !recognizer.supportsOnDeviceRecognition) {
            finish(token, UNAVAILABLE, nil);
            return;
        }
        void (^speechPermission)(void) = ^{
            if (session != token) return;
            SFSpeechRecognizerAuthorizationStatus status = SFSpeechRecognizer.authorizationStatus;
            if (status == SFSpeechRecognizerAuthorizationStatusAuthorized) {
                begin(token);
            } else if (ask && status == SFSpeechRecognizerAuthorizationStatusNotDetermined) {
                [SFSpeechRecognizer requestAuthorization:^(SFSpeechRecognizerAuthorizationStatus answer) {
                    dispatch_async(dispatch_get_main_queue(), ^{
                        if (session != token) return;
                        if (answer == SFSpeechRecognizerAuthorizationStatusAuthorized) begin(token);
                        else finish(token, DENIED, nil);
                    });
                }];
            } else finish(token, DENIED, nil);
        };
        AVAuthorizationStatus mic = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
        if (mic == AVAuthorizationStatusAuthorized) speechPermission();
        else if (ask && mic == AVAuthorizationStatusNotDetermined) {
            [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL granted) {
                dispatch_async(dispatch_get_main_queue(), ^{
                    if (session != token) return;
                    if (granted) speechPermission();
                    else finish(token, DENIED, nil);
                });
            }];
        } else finish(token, DENIED, nil);
    });
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 30 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
        finish(token, TIMEOUT, nil);
    });
}
