class Widget { public: int size() const; };
#define DEFINE_SIZE(C) inline int C::size() const { return 1; }
DEFINE_SIZE(Widget)
int broken( { return 1; }
