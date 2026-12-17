struct Holder {
  Foo value;
  Foo *pointer;
  Foo array[3];
  void (*callback)(Bar *);
  struct Tag *tag;
  enum Level level;
  std::vector<Widget> widgets;
  std::map<Key, std::shared_ptr<Value>> lookup;
  Holder *next;
  decltype(x) computed;
  auto deduced = 1;
  Return method(Param p);
  struct Nested { Payload *p; } nested;
  struct Forward;
  union { Left left; Right right; };
#ifdef FEATURE
  Guarded *a;
#else
  Otherwise *b;
#endif
};
using Foos = std::vector<Foo>;
typedef struct redisObject robj;
typedef struct dict dict;
typedef struct Wrapped { Item *item; } Wrapped;
