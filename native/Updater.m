#import <AppKit/AppKit.h>
#import <Sparkle/Sparkle.h>

// Only linked into distribution builds. Keep Rune's application delegate and menus.
@interface PinkywingUpdates : NSObject <NSMenuItemValidation>
@property (nonatomic, strong) SPUStandardUpdaterController *controller;
@end

@implementation PinkywingUpdates
+ (void)load {
    @autoreleasepool {
        [[NSNotificationCenter defaultCenter]
            addObserverForName:NSApplicationDidFinishLaunchingNotification
            object:nil queue:NSOperationQueue.mainQueue
            usingBlock:^(NSNotification *notice) {
                NSArray *args = NSProcessInfo.processInfo.arguments;
                if ([args containsObject:@"--snap"] || [args containsObject:@"--smoke-notch"]) return;

                dispatch_async(dispatch_get_main_queue(), ^{
                    static PinkywingUpdates *updates;
                    if (updates) return;
                    updates = [PinkywingUpdates new];
                    updates.controller = [[SPUStandardUpdaterController alloc]
                        initWithStartingUpdater:YES updaterDelegate:nil userDriverDelegate:nil];
                    NSMenu *appMenu = NSApp.mainMenu.itemArray.firstObject.submenu;
                    NSMenuItem *item = [appMenu insertItemWithTitle:@"Check for Updates…"
                        action:@selector(checkForUpdates:) keyEquivalent:@""
                        atIndex:MIN(1, appMenu.numberOfItems)];
                    item.target = updates.controller;
                    [updates addToggle:@"Check Automatically" action:@selector(toggleChecks:) to:appMenu at:2];
                    [updates addToggle:@"Install Updates Automatically" action:@selector(toggleInstall:) to:appMenu at:3];
                });
            }];
    }
}

- (void)addToggle:(NSString *)title action:(SEL)action to:(NSMenu *)menu at:(NSInteger)index {
    NSMenuItem *item = [menu insertItemWithTitle:title action:action keyEquivalent:@""
                                       atIndex:MIN(index, menu.numberOfItems)];
    item.target = self;
}

- (void)toggleChecks:(id)sender {
    SPUUpdater *updater = self.controller.updater;
    if (updater.automaticallyChecksForUpdates) updater.automaticallyDownloadsUpdates = NO;
    updater.automaticallyChecksForUpdates = !updater.automaticallyChecksForUpdates;
}

- (void)toggleInstall:(id)sender {
    SPUUpdater *updater = self.controller.updater;
    if (updater.allowsAutomaticUpdates && updater.automaticallyChecksForUpdates) {
        updater.automaticallyDownloadsUpdates = !updater.automaticallyDownloadsUpdates;
    }
}

- (BOOL)validateMenuItem:(NSMenuItem *)item {
    SPUUpdater *updater = self.controller.updater;
    if (item.action == @selector(toggleChecks:)) {
        item.state = updater.automaticallyChecksForUpdates ? NSControlStateValueOn : NSControlStateValueOff;
        return YES;
    }
    BOOL enabled = updater.allowsAutomaticUpdates && updater.automaticallyChecksForUpdates;
    item.state = enabled && updater.automaticallyDownloadsUpdates ? NSControlStateValueOn : NSControlStateValueOff;
    return enabled;
}
@end
