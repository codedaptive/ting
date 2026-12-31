#import "FeedItem.h"

@implementation FeedItem

+ (NSDate *)parseDate:(NSString *)value {
    static NSISO8601DateFormatter *formatter;
    static dispatch_once_t onceToken;
    dispatch_once(&onceToken, ^{
        formatter = [[NSISO8601DateFormatter alloc] init];
    });
    return [formatter dateFromString:value];
}

- (instancetype)initWithDictionary:(NSDictionary *)dictionary {
    self = [super init];
    if (self) {
        _identifier = [dictionary[@"id"] copy];
        _title = [dictionary[@"title"] copy];
        _publishedAt = [FeedItem parseDate:dictionary[@"published_at"]];
    }
    return self;
}

+ (NSArray<FeedItem *> *)itemsFromArray:(NSArray *)array {
    NSMutableArray<FeedItem *> *items = [NSMutableArray arrayWithCapacity:array.count];
    for (NSDictionary *entry in array) {
        [items addObject:[[FeedItem alloc] initWithDictionary:entry]];
    }
    return [items copy];
}

- (NSString *)displayTitle {
    if (self.title.length == 0) {
        return @"(untitled)";
    }
    return self.title;
}

@end
