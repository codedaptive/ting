#import <Foundation/Foundation.h>

@class FeedItem;

@interface FeedController : NSObject

@property (nonatomic, copy, readonly) NSArray<FeedItem *> *items;

- (instancetype)initWithPath:(NSString *)path;
- (void)reloadWithCompletion:(void (^)(NSError *error))completion;
- (void)markReadItem:(FeedItem *)item;
- (NSArray<NSString *> *)titles;

@end
