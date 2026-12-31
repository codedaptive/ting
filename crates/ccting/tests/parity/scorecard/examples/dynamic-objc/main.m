#import <Foundation/Foundation.h>
#import "ReportJob.h"

@interface ConsoleNotifier : NSObject <ReportJobDelegate>
- (void)announce:(NSString *)message;
@end

@implementation ConsoleNotifier

- (void)reportJob:(ReportJob *)job didFinishWithPath:(NSString *)path {
    NSLog(@"%@ written to %@", [job title], path);
}

- (void)reportJob:(ReportJob *)job didSkipRecords:(NSUInteger)count {
    NSLog(@"%@ skipped %lu archived records", [job title], (unsigned long)count);
}

- (void)announce:(NSString *)message {
    NSLog(@"== %@ ==", message);
}

@end

static NSArray<NSDictionary *> *SampleRecords(void) {
    return @[
        @{@"sku": @"A-100", @"name": @"Hex bolt", @"day": @"2026-12-01", @"archived": @NO},
        @{@"sku": @"A-205", @"name": @"Washer", @"day": @"2026-12-01", @"archived": @YES},
        @{@"sku": @"B-310", @"name": @"Hinge", @"day": @"2026-11-30", @"archived": @NO},
    ];
}

static id MakeExporter(NSString *format) {
    if ([format isEqualToString:@"json"]) {
        JSONExporter *exporter = [[JSONExporter alloc] init];
        exporter.prettyPrinted = YES;
        return exporter;
    }
    return [[CSVExporter alloc] initWithColumns:@[@"sku", @"name", @"day"]];
}

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        NSString *format = argc > 1 ? @(argv[1]) : @"csv";
        id exporter = MakeExporter(format);
        NSLog(@"exporting as %@", [exporter fileExtension]);

        ConsoleNotifier *notifier = [[ConsoleNotifier alloc] init];
        [notifier performSelector:@selector(announce:) withObject:@"nightly export"];

        ReportJob *summary = [[ReportJob alloc] initWithExporter:exporter directory:NSTemporaryDirectory()];
        summary.delegate = notifier;
        [summary runWithRecords:SampleRecords()];

        DailyReportJob *daily = [[DailyReportJob alloc] initWithExporter:exporter directory:NSTemporaryDirectory()];
        daily.day = @"2026-12-01";
        daily.delegate = notifier;
        [daily runWithRecords:SampleRecords()];
    }
    return 0;
}
