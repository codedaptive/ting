#import "FeedController.h"
#import "FeedItem.h"
#import "Network/HTTPClient.h"

@interface FeedController ()
@property (nonatomic, copy, readwrite) NSArray<FeedItem *> *items;
@property (nonatomic, copy) NSString *path;
@end

@implementation FeedController

- (instancetype)initWithPath:(NSString *)path {
    self = [super init];
    if (self) {
        _path = [path copy];
        _items = @[];
    }
    return self;
}

- (void)reloadWithCompletion:(void (^)(NSError *error))completion {
    [[HTTPClient sharedClient] GET:self.path parameters:nil completion:^(id response, NSError *error) {
        if (error) {
            completion(error);
            return;
        }
        self.items = [FeedItem itemsFromArray:response[@"items"]];
        completion(nil);
    }];
}

- (void)markReadItem:(FeedItem *)item {
    NSString *path = [NSString stringWithFormat:@"%@/%@/read", self.path, item.identifier];
    [[HTTPClient sharedClient] POST:path parameters:@{@"read": @YES} completion:nil];
}

- (NSArray<NSString *> *)titles {
    NSMutableArray<NSString *> *titles = [NSMutableArray arrayWithCapacity:self.items.count];
    for (FeedItem *item in self.items) {
        [titles addObject:[item displayTitle]];
    }
    return [titles copy];
}

@end
