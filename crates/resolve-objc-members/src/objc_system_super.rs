//! `objc_system_super`: the superclass of a UIKit / AppKit class.

/// UIKit / AppKit classes and their superclasses (fork `OBJC_SYSTEM_SUPERS`), for a category on a system class: an
/// `UIImageView (WebCache)` method sending `[self sd_internalSetImageWithURL:…]` reaches the `UIView (WebCache)`
/// category.
const SYSTEM_SUPERS: [(&str, &str); 52] = [
    ("UIResponder", "NSObject"),
    ("UIView", "UIResponder"),
    ("UIViewController", "UIResponder"),
    ("UIWindow", "UIView"),
    ("UIControl", "UIView"),
    ("UIButton", "UIControl"),
    ("UITextField", "UIControl"),
    ("UISwitch", "UIControl"),
    ("UISlider", "UIControl"),
    ("UISegmentedControl", "UIControl"),
    ("UIStepper", "UIControl"),
    ("UIPageControl", "UIControl"),
    ("UIDatePicker", "UIControl"),
    ("UIRefreshControl", "UIControl"),
    ("UIStackView", "UIView"),
    ("UINavigationBar", "UIView"),
    ("UIToolbar", "UIView"),
    ("UITabBar", "UIView"),
    ("UISearchBar", "UIView"),
    ("UIVisualEffectView", "UIView"),
    ("UIActivityIndicatorView", "UIView"),
    ("UIProgressView", "UIView"),
    ("UIPickerView", "UIView"),
    ("UITableViewHeaderFooterView", "UIView"),
    ("UITableViewController", "UIViewController"),
    ("UICollectionViewController", "UIViewController"),
    ("UINavigationController", "UIViewController"),
    ("UITabBarController", "UIViewController"),
    ("UIPageViewController", "UIViewController"),
    ("UISplitViewController", "UIViewController"),
    ("UIAlertController", "UIViewController"),
    ("UIHostingController", "UIViewController"),
    ("UIImageView", "UIView"),
    ("UILabel", "UIView"),
    ("UIScrollView", "UIView"),
    ("UITableView", "UIScrollView"),
    ("UICollectionView", "UIScrollView"),
    ("UITextView", "UIScrollView"),
    ("UITableViewCell", "UIView"),
    ("UICollectionReusableView", "UIView"),
    ("UICollectionViewCell", "UICollectionReusableView"),
    ("MKAnnotationView", "UIView"),
    ("MKMapView", "UIView"),
    ("NSResponder", "NSObject"),
    ("NSView", "NSResponder"),
    ("NSViewController", "NSResponder"),
    ("NSWindow", "NSResponder"),
    ("NSControl", "NSView"),
    ("NSImageView", "NSControl"),
    ("NSButton", "NSControl"),
    ("NSTextField", "NSControl"),
    ("NSTableView", "NSControl"),
];

/// The superclass the UIKit / AppKit table gives `name`, or `None` for a class it does not list.
pub fn objc_system_super(name: &str) -> Option<&'static str> {
    SYSTEM_SUPERS
        .iter()
        .find(|(class, _)| *class == name)
        .map(|(_, sup)| *sup)
}
