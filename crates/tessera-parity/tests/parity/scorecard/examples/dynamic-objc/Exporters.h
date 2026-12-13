#import <Foundation/Foundation.h>

@protocol RecordExporter <NSObject>
- (NSString *)exportRecords:(NSArray<NSDictionary *> *)records;
- (NSString *)fileExtension;
@end

@interface CSVExporter : NSObject <RecordExporter>
@property (nonatomic, copy) NSArray<NSString *> *columns;
- (instancetype)initWithColumns:(NSArray<NSString *> *)columns;
@end

@interface JSONExporter : NSObject <RecordExporter>
@property (nonatomic) BOOL prettyPrinted;
@end
