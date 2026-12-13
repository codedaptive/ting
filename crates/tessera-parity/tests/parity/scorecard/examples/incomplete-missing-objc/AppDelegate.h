#import <UIKit/UIKit.h>

@class FeedController;

@interface AppDelegate : UIResponder <UIApplicationDelegate>

@property (nonatomic, strong) UIWindow *window;
@property (nonatomic, strong) FeedController *feedController;

- (void)refreshFeed;

@end
