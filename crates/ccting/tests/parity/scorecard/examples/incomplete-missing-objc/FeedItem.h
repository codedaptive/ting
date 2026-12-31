#import <Foundation/Foundation.h>

@interface FeedItem : NSObject

@property (nonatomic, copy, readonly) NSString *identifier;
@property (nonatomic, copy, readonly) NSString *title;
@property (nonatomic, strong, readonly) NSDate *publishedAt;

- (instancetype)initWithDictionary:(NSDictionary *)dictionary;
+ (NSArray<FeedItem *> *)itemsFromArray:(NSArray *)array;
- (NSString *)displayTitle;

@end
