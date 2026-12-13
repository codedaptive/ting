#import "AppDelegate.h"
#import "FeedController.h"
#import "FeedItem.h"
#import "Network/HTTPClient.h"

@implementation AppDelegate

- (BOOL)application:(UIApplication *)application didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    [HTTPClient configureWithBaseURL:[NSURL URLWithString:@"https://api.example.com"]];
    self.feedController = [[FeedController alloc] initWithPath:@"/v1/feed"];
    [self refreshFeed];
    return YES;
}

- (void)refreshFeed {
    [self.feedController reloadWithCompletion:^(NSError *error) {
        if (error) {
            [self logError:error];
            return;
        }
        [self showTitles:[self.feedController titles]];
        FeedItem *first = self.feedController.items.firstObject;
        if (first) {
            [self.feedController markReadItem:first];
        }
    }];
}

- (void)showTitles:(NSArray<NSString *> *)titles {
    for (NSString *title in titles) {
        NSLog(@"%@", title);
    }
}

- (void)logError:(NSError *)error {
    NSLog(@"feed failed: %@", error.localizedDescription);
    [[HTTPClient sharedClient] cancelAllRequests];
}

- (void)applicationWillResignActive:(UIApplication *)application {
    [[HTTPClient sharedClient] cancelAllRequests];
}

@end
