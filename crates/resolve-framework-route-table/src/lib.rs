//! Framework route table for reference resolution.

mod add_route_to;
mod app_root_for;
mod cached_table;
mod destinations_for_href;
mod href_destination;
mod insertion_map;
mod insertion_map_default;
mod insertion_map_get;
mod insertion_map_get_or_default;
mod insertion_map_insert;
mod insertion_map_is_empty;
mod insertion_map_iter;
mod insertion_map_values;
mod match_route;
mod rooted_route_table;
mod route_entry;
mod route_table;
mod routes_for_file;

pub use add_route_to::add_route_to;
pub use app_root_for::app_root_for;
pub use cached_table::cached_table;
pub use destinations_for_href::destinations_for_href;
pub use href_destination::HrefDestination;
pub use insertion_map::InsertionMap;
pub use rooted_route_table::RootedRouteTable;
pub use route_entry::RouteEntry;
pub use route_table::RouteTable;
pub use routes_for_file::routes_for_file;
