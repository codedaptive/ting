#import "Exporters.h"

@implementation CSVExporter

- (instancetype)initWithColumns:(NSArray<NSString *> *)columns {
    self = [super init];
    if (self) {
        _columns = [columns copy];
    }
    return self;
}

- (NSString *)exportRecords:(NSArray<NSDictionary *> *)records {
    NSMutableArray<NSString *> *lines = [NSMutableArray arrayWithObject:[self.columns componentsJoinedByString:@","]];
    for (NSDictionary *record in records) {
        [lines addObject:[self lineForRecord:record]];
    }
    return [lines componentsJoinedByString:@"\n"];
}

- (NSString *)lineForRecord:(NSDictionary *)record {
    NSMutableArray<NSString *> *cells = [NSMutableArray array];
    for (NSString *column in self.columns) {
        id value = record[column] ?: @"";
        [cells addObject:[value description]];
    }
    return [cells componentsJoinedByString:@","];
}

- (NSString *)fileExtension {
    return @"csv";
}

@end

@implementation JSONExporter

- (NSString *)exportRecords:(NSArray<NSDictionary *> *)records {
    NSJSONWritingOptions options = self.prettyPrinted ? NSJSONWritingPrettyPrinted : 0;
    NSData *data = [NSJSONSerialization dataWithJSONObject:records options:options error:NULL];
    return [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
}

- (NSString *)fileExtension {
    return @"json";
}

@end
