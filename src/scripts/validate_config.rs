// perform the Lua query, return Result
use super::libs::lua_query_config_validation;

pub fn validate_config() -> Result<String, (i32, String)> {

    // completely forgot about timing this shit, hopefully wont have to rebuild completely...
    return lua_query_config_validation("validate_lua", vec![]);

}
