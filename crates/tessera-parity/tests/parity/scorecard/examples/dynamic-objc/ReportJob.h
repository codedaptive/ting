#import <Foundation/Foundation.h>
#import "Exporters.h"

@class ReportJob;

@protocol ReportJobDelegate <NSObject>
- (void)reportJob:(ReportJob *)job didFinishWithPath:(NSString *)path;
@optional
- (void)reportJob:(ReportJob *)job didSkipRecords:(NSUInteger)count;
@end

@interface ReportJob : NSObject
@property (nonatomic, strong) id<RecordExporter> exporter;
@property (nonatomic, weak) id<ReportJobDelegate> delegate;
@property (nonatomic, copy) NSString *directory;
- (instancetype)initWithExporter:(id<RecordExporter>)exporter directory:(NSString *)directory;
- (NSString *)title;
- (NSArray<NSDictionary *> *)selectRecords:(NSArray<NSDictionary *> *)records;
- (void)runWithRecords:(NSArray<NSDictionary *> *)records;
@end

@interface DailyReportJob : ReportJob
@property (nonatomic, copy) NSString *day;
@end

@interface NSDictionary (ReportFields)
- (BOOL)isActiveRecord;
@end
