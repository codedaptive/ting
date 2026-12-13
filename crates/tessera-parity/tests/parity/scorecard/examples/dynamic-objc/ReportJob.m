#import "ReportJob.h"

@implementation NSDictionary (ReportFields)

- (BOOL)isActiveRecord {
    return ![self[@"archived"] boolValue];
}

@end

@implementation ReportJob

- (instancetype)initWithExporter:(id<RecordExporter>)exporter directory:(NSString *)directory {
    self = [super init];
    if (self) {
        _exporter = exporter;
        _directory = [directory copy];
    }
    return self;
}

- (NSString *)title {
    return @"report";
}

- (NSArray<NSDictionary *> *)selectRecords:(NSArray<NSDictionary *> *)records {
    NSPredicate *active = [NSPredicate predicateWithBlock:^BOOL(NSDictionary *record, NSDictionary *bindings) {
        return [record isActiveRecord];
    }];
    return [records filteredArrayUsingPredicate:active];
}

- (void)runWithRecords:(NSArray<NSDictionary *> *)records {
    NSArray<NSDictionary *> *selected = [self selectRecords:records];
    NSString *body = [self.exporter exportRecords:selected];
    NSString *name = [[self title] stringByAppendingPathExtension:[self.exporter fileExtension]];
    NSString *path = [self.directory stringByAppendingPathComponent:name];
    [body writeToFile:path atomically:YES encoding:NSUTF8StringEncoding error:NULL];

    NSUInteger skipped = records.count - selected.count;
    if (skipped > 0 && [self.delegate respondsToSelector:@selector(reportJob:didSkipRecords:)]) {
        [self.delegate reportJob:self didSkipRecords:skipped];
    }
    [self.delegate reportJob:self didFinishWithPath:path];
}

@end

@implementation DailyReportJob

- (NSString *)title {
    return [NSString stringWithFormat:@"daily-%@", self.day];
}

- (NSArray<NSDictionary *> *)selectRecords:(NSArray<NSDictionary *> *)records {
    NSArray<NSDictionary *> *active = [super selectRecords:records];
    NSPredicate *sameDay = [NSPredicate predicateWithFormat:@"day == %@", self.day];
    return [active filteredArrayUsingPredicate:sameDay];
}

@end
