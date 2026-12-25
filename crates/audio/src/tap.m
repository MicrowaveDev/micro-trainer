#import <Foundation/Foundation.h>
#import <CoreAudio/AudioHardwareTapping.h>
#import <CoreAudio/CATapDescription.h>

// A private mono process tap is the sole input of a private aggregate.
// No default input device or application exclusion list is substituted.
typedef struct {
    AudioObjectID tap, aggregate;
    AudioDeviceIOProcID proc;
    void *context;
    UInt32 rate;
} MTDevice;
extern void mt_receive(void *, const float *, UInt32, UInt32);

static OSStatus receive(AudioDeviceID id, const AudioTimeStamp *now,
                        const AudioBufferList *input, const AudioTimeStamp *stamp,
                        AudioBufferList *output, const AudioTimeStamp *outStamp, void *ctx) {
    (void)id; (void)now; (void)stamp; (void)output; (void)outStamp;
    MTDevice *device = ctx;
    if (input && input->mNumberBuffers == 1 && input->mBuffers[0].mNumberChannels == 1) {
        AudioBuffer b = input->mBuffers[0];
        mt_receive(device->context, b.mData, b.mDataByteSize / sizeof(float), device->rate);
    } else {
        mt_receive(device->context, NULL, 0, 0);
    }
    return noErr;
}

void mt_stop(MTDevice *device) {
    if (device->proc) {
        AudioDeviceStop(device->aggregate, device->proc);
        AudioDeviceDestroyIOProcID(device->aggregate, device->proc);
    }
    if (device->aggregate) AudioHardwareDestroyAggregateDevice(device->aggregate);
    if (@available(macOS 14.2, *)) {
        if (device->tap) AudioHardwareDestroyProcessTap(device->tap);
    }
    free(device);
}

OSStatus mt_start(void *context, MTDevice **out) {
    @autoreleasepool {
        if (@available(macOS 14.2, *)) {
            MTDevice *device = calloc(1, sizeof(MTDevice));
            if (!device) return -1;
            device->context = context;
            CATapDescription *desc = [[CATapDescription alloc] initMonoGlobalTapButExcludeProcesses:@[]];
            desc.privateTap = YES;
            desc.name = @"Micro Trainer • Call";
            OSStatus status = AudioHardwareCreateProcessTap(desc, &device->tap);
            if (!status) {
                NSDictionary *config = @{
                    @kAudioAggregateDeviceUIDKey: [NSUUID UUID].UUIDString,
                    @kAudioAggregateDeviceNameKey: desc.name,
                    @kAudioAggregateDeviceIsPrivateKey: @YES,
                    @kAudioAggregateDeviceTapAutoStartKey: @YES,
                    @kAudioAggregateDeviceTapListKey: @[@{
                        @kAudioSubTapUIDKey: desc.UUID.UUIDString,
                        @kAudioSubTapDriftCompensationKey: @YES
                    }]
                };
                status = AudioHardwareCreateAggregateDevice((__bridge CFDictionaryRef)config,
                                                            &device->aggregate);
            }
            if (!status) {
                AudioStreamBasicDescription fmt = {0};
                UInt32 size = sizeof(fmt);
                AudioObjectPropertyAddress addr = {
                    kAudioDevicePropertyStreamFormat, kAudioObjectPropertyScopeInput, 0
                };
                status = AudioObjectGetPropertyData(device->aggregate, &addr, 0, NULL, &size, &fmt);
                if (!status && (fmt.mFormatID != kAudioFormatLinearPCM ||
                                !(fmt.mFormatFlags & kAudioFormatFlagIsFloat) ||
                                fmt.mBitsPerChannel != 32 || fmt.mChannelsPerFrame != 1 ||
                                fmt.mSampleRate < 8000 || fmt.mSampleRate > 192000)) status = -2;
                device->rate = (UInt32)fmt.mSampleRate;
            }
            if (!status) status = AudioDeviceCreateIOProcID(device->aggregate, receive, device, &device->proc);
            if (!status) status = AudioDeviceStart(device->aggregate, device->proc);
            if (status) mt_stop(device);
            else *out = device;
            return status;
        }
        return -3;
    }
}

#import <AVFoundation/AVFoundation.h>

// Run only on a background worker. A denied microphone may otherwise produce
// silent buffers, which look indistinguishable from a quiet room.
bool mt_authorize_mic(void) {
    @autoreleasepool {
        if (@available(macOS 14.2, *)) {
            AVAuthorizationStatus status = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
            if (status == AVAuthorizationStatusNotDetermined) {
                dispatch_semaphore_t ready = dispatch_semaphore_create(0);
                [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL granted) {
                    (void)granted;
                    dispatch_semaphore_signal(ready);
                }];
                if (dispatch_semaphore_wait(ready, dispatch_time(DISPATCH_TIME_NOW, 30 * NSEC_PER_SEC))) return false;
                status = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
            }
            return status == AVAuthorizationStatusAuthorized;
        }
        // mt_start will report the unsupported OS version.
        return true;
    }
}
